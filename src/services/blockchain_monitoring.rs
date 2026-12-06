use laravel::cache;
use laravel::db::{self, col};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::Duration;

use crate::services::multichain::MultiChain;

/// The cache key that holds the circuit breaker state.
const CIRCUIT_BREAKER_KEY: &str = "blockchain:circuit_breaker";
/// The cache key that holds the last health check result.
const HEALTH_CHECK_KEY: &str = "blockchain:health_check";
/// Consecutive failures that open the circuit.
const FAILURE_THRESHOLD: u32 = 5;
/// How long the circuit stays open before a half-open probe.
const RECOVERY_TIME: Duration = Duration::from_secs(300);
/// How long a health check result stays cached.
const HEALTH_CHECK_TTL: Duration = Duration::from_secs(60);

/// The circuit breaker state kept in the cache.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct CircuitState {
    failures: u32,
    opened_at: Option<Timestamp>,
    recovery_time: Option<Timestamp>,
}

/// Health monitoring for the blockchain node, with a circuit breaker that
/// stops probing a node that keeps failing.
pub struct BlockchainMonitoringService;

impl BlockchainMonitoringService {
    /// Whether the node answered the last health check.
    pub async fn is_healthy(multichain: &MultiChain) -> laravel::Result<bool> {
        if Self::is_circuit_open(multichain).await? {
            return Ok(false);
        }

        if let Some(healthy) = cache::get::<bool>(HEALTH_CHECK_KEY).await? {
            return Ok(healthy);
        }

        let healthy = Self::perform_health_check(multichain).await?;
        cache::put(HEALTH_CHECK_KEY, healthy, HEALTH_CHECK_TTL).await?;

        Ok(healthy)
    }

    /// Whether the circuit breaker blocks requests.
    pub async fn is_circuit_open(multichain: &MultiChain) -> laravel::Result<bool> {
        let Some(state) = Self::circuit_state().await? else {
            return Ok(false);
        };
        let Some(recovery_time) = state.recovery_time else {
            return Ok(false);
        };

        if recovery_time > laravel::now().timestamp() {
            return Ok(true);
        }

        // The recovery window passed, so probe the node before closing the circuit.
        match multichain.get_info().await {
            Ok(info) if info.get("nodeaddress").is_some() => {
                tracing::info!("Blockchain circuit breaker closed after a successful recovery probe");
                Self::close_circuit().await?;

                Ok(false)
            }
            Ok(_) => {
                tracing::warn!("Blockchain circuit breaker recovery probe failed; staying open");
                Self::extend_recovery_time().await?;

                Ok(true)
            }
            Err(error) => {
                tracing::warn!(%error, "Blockchain circuit breaker recovery probe failed; staying open");
                Self::extend_recovery_time().await?;

                Ok(true)
            }
        }
    }

    /// The health status shown on the blockchain explorer.
    pub async fn health_status(multichain: &MultiChain) -> laravel::Result<Value> {
        Self::health_status_with_probe(multichain, None).await
    }

    /// The health status shown on the blockchain explorer, reusing an already
    /// known probe of the node so that no extra request is sent.
    pub async fn health_status_with_probe(multichain: &MultiChain, probe: Option<bool>) -> laravel::Result<Value> {
        let healthy = match probe {
            Some(reachable) => {
                if reachable {
                    Self::record_success().await?;
                } else {
                    Self::record_failure().await?;
                }

                reachable
            }
            None => Self::is_healthy(multichain).await?,
        };
        let state = Self::circuit_state().await?.unwrap_or_default();
        let circuit_open = Self::is_circuit_open(multichain).await?;

        Ok(json!({
            "status": if healthy { "healthy" } else { "unhealthy" },
            "circuit_breaker": {
                "is_open": circuit_open,
                "failures": state.failures,
                "recovery_time": state.recovery_time.map(|time| time.format("%Y-%m-%d %H:%M:%S").to_string()),
            },
            "queue": {
                "pending_jobs": db::table("jobs").count().await?,
                "failed_jobs_24h": db::table("failed_jobs")
                    .filter(col("failed_at").ge(laravel::now().minus(24.hours()).timestamp()))
                    .count()
                    .await?,
            },
            "documents": {
                "pending_1h": db::table("procurement_documents")
                    .filter(col("created_at").ge(laravel::now().minus(1.hours()).timestamp()))
                    .filter(col("blockchain_write_status").ne("confirmed"))
                    .count()
                    .await?,
                "failed_24h": db::table("procurement_documents")
                    .filter(col("blockchain_write_status").eq("failed"))
                    .filter(col("updated_at").ge(laravel::now().minus(24.hours()).timestamp()))
                    .count()
                    .await?,
            },
            "checked_at": laravel::now().format("%Y-%m-%dT%H:%M:%SZ"),
        }))
    }

    /// Clear the circuit breaker and the cached health check.
    pub async fn reset_circuit_breaker() -> laravel::Result<()> {
        cache::forget(CIRCUIT_BREAKER_KEY).await?;
        cache::forget(HEALTH_CHECK_KEY).await?;
        tracing::info!("Blockchain circuit breaker manually reset by an administrator");

        Ok(())
    }

    /// Probe the node and record the outcome.
    async fn perform_health_check(multichain: &MultiChain) -> laravel::Result<bool> {
        match multichain.get_info().await {
            Ok(info) if info.get("nodeaddress").is_some() => {
                Self::record_success().await?;

                Ok(true)
            }
            Ok(_) => {
                Self::record_failure().await?;

                Ok(false)
            }
            Err(error) => {
                tracing::warn!(%error, "Blockchain health check failed");
                Self::record_failure().await?;

                Ok(false)
            }
        }
    }

    /// Record a successful node operation, closing the circuit.
    pub async fn record_success() -> laravel::Result<()> {
        Self::close_circuit().await?;
        cache::forget(HEALTH_CHECK_KEY).await?;

        Ok(())
    }

    /// Record a failed node operation, opening the circuit once the threshold is reached.
    pub async fn record_failure() -> laravel::Result<()> {
        let mut state = Self::circuit_state().await?.unwrap_or_default();
        state.failures += 1;

        if state.failures >= FAILURE_THRESHOLD && state.opened_at.is_none() {
            state.opened_at = Some(laravel::now().timestamp());
            state.recovery_time = Some(laravel::now().plus(5.minutes()).timestamp());
            tracing::error!(
                failures = state.failures,
                recovery_time = %state.recovery_time.unwrap_or_default().format("%Y-%m-%d %H:%M:%S"),
                "Blockchain circuit breaker opened"
            );
        }

        cache::put(CIRCUIT_BREAKER_KEY, &state, RECOVERY_TIME + Duration::from_secs(60)).await?;
        cache::forget(HEALTH_CHECK_KEY).await?;

        Ok(())
    }

    /// Close the circuit breaker.
    async fn close_circuit() -> laravel::Result<()> {
        cache::forget(CIRCUIT_BREAKER_KEY).await?;

        Ok(())
    }

    /// Push the recovery window back after a failed half-open probe.
    async fn extend_recovery_time() -> laravel::Result<()> {
        if let Some(mut state) = Self::circuit_state().await? {
            state.recovery_time = Some(laravel::now().plus(5.minutes()).timestamp());
            cache::put(CIRCUIT_BREAKER_KEY, &state, RECOVERY_TIME + Duration::from_secs(60)).await?;
        }

        Ok(())
    }

    /// The stored circuit breaker state.
    async fn circuit_state() -> laravel::Result<Option<CircuitState>> {
        cache::get::<CircuitState>(CIRCUIT_BREAKER_KEY).await
    }
}
