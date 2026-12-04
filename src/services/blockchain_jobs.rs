use laravel::cache;
use laravel::prelude::*;
use laravel::queue::Attempt;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct JobSnapshot {
    pub status: String,
    pub procurement_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub async fn start(job_id: &str, procurement_id: i64) -> laravel::Result<()> {
    let snapshot = JobSnapshot {
        status: "pending".to_owned(),
        procurement_id,
        result: None,
        error: None,
    };

    cache::add(&cache_key(job_id), snapshot, 1.hour()).await?;
    Ok(())
}

pub async fn complete(job_id: &str, procurement_id: i64, result: Value) -> laravel::Result<()> {
    let snapshot = JobSnapshot {
        status: "done".to_owned(),
        procurement_id,
        result: Some(result),
        error: None,
    };

    cache::put(&cache_key(job_id), snapshot, 1.hour()).await?;
    Ok(())
}

pub async fn fail(job_id: &str, procurement_id: i64, error: &str) -> laravel::Result<()> {
    let snapshot = JobSnapshot {
        status: "failed".to_owned(),
        procurement_id,
        result: None,
        error: Some(sanitize_error(error)),
    };

    cache::put(&cache_key(job_id), snapshot, 1.hour()).await?;
    Ok(())
}

pub async fn get(job_id: &str) -> laravel::Result<Option<JobSnapshot>> {
    cache::get(&cache_key(job_id)).await
}

pub async fn mark_retry_if_needed(
    attempt: &Attempt,
    persisted_job_id: Option<&str>,
    procurement_id: i64,
    error: &str,
) -> laravel::Result<()> {
    if attempt.number() <= 1 {
        return Ok(());
    }

    mark_retrying(attempt, persisted_job_id, procurement_id, error).await
}

pub async fn mark_retrying(
    attempt: &Attempt,
    persisted_job_id: Option<&str>,
    procurement_id: i64,
    error: &str,
) -> laravel::Result<()> {
    let attempt_id = attempt.id().to_string();
    let snapshot = JobSnapshot {
        status: "retrying".to_owned(),
        procurement_id,
        result: None,
        error: Some(error.to_owned()),
    };
    write_snapshot(&attempt_id, persisted_job_id, &snapshot).await?;

    Ok(())
}

pub async fn complete_attempt(
    attempt: &Attempt,
    persisted_job_id: Option<&str>,
    procurement_id: i64,
    result: Value,
) -> laravel::Result<()> {
    let attempt_id = attempt.id().to_string();
    let snapshot = JobSnapshot {
        status: "done".to_owned(),
        procurement_id,
        result: Some(result),
        error: None,
    };
    write_snapshot(&attempt_id, persisted_job_id, &snapshot).await?;

    Ok(())
}

pub async fn fail_attempt(
    attempt: &Attempt,
    persisted_job_id: Option<&str>,
    procurement_id: i64,
    error: &str,
) -> laravel::Result<()> {
    let attempt_id = attempt.id().to_string();
    let snapshot = JobSnapshot {
        status: "failed".to_owned(),
        procurement_id,
        result: None,
        error: Some(sanitize_error(error)),
    };
    write_snapshot(&attempt_id, persisted_job_id, &snapshot).await?;

    Ok(())
}

pub fn payload(snapshot: &JobSnapshot) -> Value {
    serde_json::to_value(snapshot).unwrap_or_else(|_| serde_json::json!({ "status": "pending" }))
}

async fn write_snapshot(
    attempt_id: &str,
    persisted_job_id: Option<&str>,
    snapshot: &JobSnapshot,
) -> laravel::Result<()> {
    cache::put(&cache_key(attempt_id), snapshot, 1.hour()).await?;

    let Some(job_id) = persisted_job_id.filter(|job_id| *job_id != attempt_id) else {
        return Ok(());
    };

    let Some(existing) = get(job_id).await? else {
        return Ok(());
    };

    if existing.procurement_id == snapshot.procurement_id && existing.status == "pending" {
        cache::put(&cache_key(job_id), snapshot, 1.hour()).await?;
    }

    Ok(())
}

fn cache_key(job_id: &str) -> String {
    format!("blockchain_job:{job_id}")
}

fn sanitize_error(error: &str) -> String {
    let sanitized = error.trim();
    if sanitized.is_empty() {
        return "Blockchain write failed. Please try again or contact support.".to_owned();
    }

    sanitized.chars().take(200).collect()
}
