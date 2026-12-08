use laravel::cache;
use laravel::db::{self, col};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde::Serialize;
use std::time::Duration;

use crate::services::multichain::MultiChain;

/// The cache key that holds the last health check result.
const HEALTH_CHECK_KEY: &str = "blockchain:health_check";
/// How long a health check result stays cached.
const HEALTH_CHECK_TTL: Duration = Duration::from_secs(60);

/// Health monitoring for the blockchain node.
///
/// The health of the node is a probe of the node itself; the queue and the
/// document metrics come from the mirror.
pub struct BlockchainMonitoringService;

#[derive(Serialize)]
pub struct HealthStatus {
    status: NodeHealth,
    queue: QueueMetrics,
    documents: DocumentMetrics,
    checked_at: Timestamp,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum NodeHealth {
    Healthy,
    Unhealthy,
}

#[derive(Serialize)]
struct QueueMetrics {
    pending_jobs: u64,
    failed_jobs_24h: u64,
}

#[derive(Serialize)]
struct DocumentMetrics {
    pending_1h: u64,
    failed_24h: u64,
}

impl BlockchainMonitoringService {
    /// Whether the node answered the last health check.
    pub async fn is_healthy(multichain: &MultiChain) -> laravel::Result<bool> {
        if let Some(healthy) = cache::get::<bool>(HEALTH_CHECK_KEY).await? {
            return Ok(healthy);
        }

        let healthy = Self::perform_health_check(multichain).await?;
        cache::put(HEALTH_CHECK_KEY, healthy, HEALTH_CHECK_TTL).await?;

        Ok(healthy)
    }

    /// The health status shown on the blockchain explorer.
    pub async fn health_status(multichain: &MultiChain) -> laravel::Result<HealthStatus> {
        Self::health_status_with_probe(multichain, None).await
    }

    /// The health status shown on the blockchain explorer, reusing an already
    /// known probe of the node so that no extra request is sent.
    pub async fn health_status_with_probe(
        multichain: &MultiChain,
        probe: Option<bool>,
    ) -> laravel::Result<HealthStatus> {
        let healthy = match probe {
            Some(reachable) => reachable,
            None => Self::is_healthy(multichain).await?,
        };

        Ok(HealthStatus {
            status: if healthy {
                NodeHealth::Healthy
            } else {
                NodeHealth::Unhealthy
            },
            queue: QueueMetrics {
                pending_jobs: db::table("jobs").count().await?,
                failed_jobs_24h: db::table("failed_jobs")
                    .filter(col("failed_at").ge(laravel::now().minus(24.hours()).timestamp()))
                    .count()
                    .await?,
            },
            documents: DocumentMetrics {
                pending_1h: db::table("procurement_documents")
                    .filter(col("created_at").ge(laravel::now().minus(1.hours()).timestamp()))
                    .filter(col("blockchain_write_status").ne("confirmed"))
                    .count()
                    .await?,
                failed_24h: db::table("procurement_documents")
                    .filter(col("blockchain_write_status").eq("failed"))
                    .filter(col("updated_at").ge(laravel::now().minus(24.hours()).timestamp()))
                    .count()
                    .await?,
            },
            checked_at: laravel::now().timestamp(),
        })
    }

    /// Probe the node.
    async fn perform_health_check(multichain: &MultiChain) -> laravel::Result<bool> {
        match multichain.get_info().await {
            Ok(info) if info.get("nodeaddress").is_some() => Ok(true),
            Ok(_) => Ok(false),
            Err(error) => {
                tracing::warn!(%error, "Blockchain health check failed");

                Ok(false)
            }
        }
    }
}
