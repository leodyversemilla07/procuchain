use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{InvalidInput, Valid};
use serde_json::json;

use crate::jobs::publish_procurement_decision::PublishProcurementDecision;
use crate::models::{Procurement, ProcurementPolicy, User};
use crate::services::{audit_logs, blockchain_jobs, workflow};

#[laravel::input]
#[validate(authenticated)]
pub struct StageDecisionInput {
    #[validate(required, max_length(50))]
    pr_number: String,
    #[validate(required, min_length(5), max_length(255))]
    procurement_title: String,
    #[validate(max_length(10))]
    conference_held: Option<String>,
    #[validate(max_length(10))]
    supplemental_bid_needed: Option<String>,
}

pub async fn pre_procurement_conference(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StageDecisionInput>,
) -> laravel::Result<Response> {
    let was_held = decision_value(input.conference_held, "conference_held")?;
    dispatch(
        &user,
        input.pr_number,
        input.procurement_title,
        "pre_procurement_conference",
        was_held,
    )
    .await
}

pub async fn pre_bid_conference(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StageDecisionInput>,
) -> laravel::Result<Response> {
    let was_held = decision_value(input.conference_held, "conference_held")?;
    dispatch(
        &user,
        input.pr_number,
        input.procurement_title,
        "pre_bid_conference",
        was_held,
    )
    .await
}

pub async fn supplemental_bid_bulletin(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StageDecisionInput>,
) -> laravel::Result<Response> {
    let was_held = decision_value(input.supplemental_bid_needed, "supplemental_bid_needed")?;
    dispatch(
        &user,
        input.pr_number,
        input.procurement_title,
        "supplemental_bid_bulletin",
        was_held,
    )
    .await
}

async fn dispatch(
    user: &User,
    pr_number: String,
    procurement_title: String,
    decision_type: &'static str,
    was_held: bool,
) -> laravel::Result<Response> {
    let mut procurement = Procurement::query()
        .filter(Procurement::pr_number.eq(&pr_number))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    user.authorize(ProcurementPolicy::manage_stage, &procurement).await?;
    if procurement.title != procurement_title {
        return Err(InvalidInput::new()
            .with(
                "procurement_title",
                "The procurement title does not match this request.",
            )
            .into());
    }
    if procurement.current_stage.as_deref() != Some(decision_type) || procurement.blockchain_write_status == "pending" {
        return Err(laravel::abort(409));
    }

    let is_configured = workflow::active_workflows()
        .await?
        .into_iter()
        .find(|item| item["mode"] == procurement.procurement_mode)
        .and_then(|item| item["stages"].as_array().cloned())
        .is_some_and(|stages| stages.iter().any(|stage| stage["id"] == decision_type));
    if !is_configured {
        return Err(laravel::abort(404));
    }

    let job_id = PublishProcurementDecision {
        procurement: procurement.clone(),
        decision_type: decision_type.to_owned(),
        was_held,
        user_address: user.blockchain_address.clone().unwrap_or_else(|| user.email.clone()),
        user_name: user.name.clone(),
        user_id: Some(user.id),
    }
    .dispatch()
    .await?
    .expect("non-unique jobs are always queued")
    .to_string();
    update!(procurement {
        job_id: Some(job_id.clone()),
        blockchain_write_status: "pending".to_owned(),
        blockchain_write_error: None::<String>,
    })
    .await?;
    if let Err(error) = blockchain_jobs::start(&job_id, procurement.id).await {
        tracing::warn!(%error, %job_id, "Failed to initialize blockchain job status");
    }
    let action = match decision_type {
        "pre_bid_conference" => "procurement.pre_bid_decision_published",
        "supplemental_bid_bulletin" => "procurement.supplemental_bulletin_published",
        _ => "procurement.decision_published",
    };
    audit_logs::record(
        action,
        Some("procurement"),
        Some(&procurement.pr_number),
        None,
        Some(json!({"decision_type": decision_type, "held": was_held, "job_id": job_id})),
    )
    .await;

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({ "job_id": job_id, "status": "pending", "held": was_held })),
    )
        .into_response())
}

fn decision_value(value: Option<String>, field: &str) -> laravel::Result<bool> {
    match value.as_deref() {
        Some("1" | "true") => Ok(true),
        Some("0" | "false") => Ok(false),
        _ => Err(InvalidInput::new()
            .with(
                field,
                "Choose whether the conference was held or the bulletin was needed.",
            )
            .into()),
    }
}
