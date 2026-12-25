use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{InvalidInput, Valid};

use crate::jobs::transition_procurement_stage::TransitionProcurementStage;
use crate::models::{Procurement, ProcurementPolicy, User};
use crate::services::{audit_logs, blockchain_jobs, workflow};

#[laravel::input]
#[validate(authenticated)]
pub struct RepeatProcurementStage {
    #[validate(max_length(500))]
    reason: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((pr_number, stage)): Params<(String, String)>,
    Valid(input): Valid<RepeatProcurementStage>,
) -> laravel::Result<Response> {
    let mut procurement = Procurement::query()
        .filter(Procurement::pr_number.eq(&pr_number))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    user.authorize(ProcurementPolicy::manage_stage, &procurement).await?;
    if procurement.current_stage.as_deref() != Some(&stage) || procurement.blockchain_write_status == "pending" {
        return Err(laravel::abort(409));
    }

    let workflow = workflow::active_workflows()
        .await?
        .into_iter()
        .find(|workflow| workflow["mode"] == procurement.procurement_mode)
        .ok_or_else(|| laravel::abort(404))?;
    let stage_config = workflow["stages"]
        .as_array()
        .and_then(|stages| stages.iter().find(|config| config["id"] == stage))
        .ok_or_else(|| laravel::abort(404))?;
    if stage_config["phase"] != "procurement" || stage_config["repeatable"] != true {
        return Err(InvalidInput::new()
            .with("stage", "This procurement stage cannot be repeated.")
            .into());
    }

    let reason = input
        .reason
        .unwrap_or_else(|| "Additional bulletin required".to_owned());
    let transition = TransitionProcurementStage {
        procurement: procurement.clone(),
        stage: stage.clone(),
        action: "repeat".to_owned(),
        reason: Some(reason.clone()),
        completion_status: None,
        next_stage: None,
        next_stage_status: None,
        document_count: 0,
        user_address: user.blockchain_address.clone().unwrap_or_else(|| user.email.clone()),
        user_name: user.name,
        user_id: Some(user.id),
    };
    let job_id = transition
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
    audit_logs::record(
        "procurement.stage_repeated",
        Some("procurement"),
        Some(&procurement.pr_number),
        None,
        Some(serde_json::json!({"stage": stage, "reason": reason, "job_id": job_id})),
    )
    .await;

    Ok((
        StatusCode::ACCEPTED,
        Json(serde_json::json!({ "job_id": job_id, "status": "pending" })),
    )
        .into_response())
}
