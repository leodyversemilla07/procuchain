use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{InvalidInput, Valid};
use serde_json::Value;

use crate::jobs::transition_procurement_stage::TransitionProcurementStage;
use crate::models::{Procurement, ProcurementDocument, ProcurementPolicy, User};
use crate::services::{audit_logs, blockchain_jobs, workflow};

#[laravel::input]
#[validate(authenticated)]
pub struct SkipProcurementStage {
    #[validate(max_length(500))]
    reason: Option<String>,
}

pub async fn complete(
    Authenticated(user): Authenticated<User>,
    Params((pr_number, stage)): Params<(String, String)>,
) -> laravel::Result<Response> {
    complete_stage(&user, &pr_number, &stage).await
}

pub async fn complete_initiation(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
) -> laravel::Result<Response> {
    complete_stage(&user, &pr_number, "procurement_initiation").await
}

async fn complete_stage(user: &User, pr_number: &str, stage: &str) -> laravel::Result<Response> {
    let mut procurement = find_procurement(pr_number).await?;
    authorize_stage_action(user, &procurement, stage).await?;

    let workflow = active_workflow(&procurement.procurement_mode).await?;
    let stages = workflow["stages"].as_array().ok_or_else(|| laravel::abort(422))?;
    let stage_config = stages
        .iter()
        .find(|config| config["id"] == stage)
        .ok_or_else(|| laravel::abort(404))?;
    let required = workflow::string_values(&stage_config["required_documents"]);
    let documents = ProcurementDocument::query()
        .filter(ProcurementDocument::procurement_id.eq(procurement.id))
        .filter(ProcurementDocument::stage.eq(stage))
        .filter(ProcurementDocument::is_active.eq(true))
        .filter(ProcurementDocument::blockchain_write_status.eq("done"))
        .get()
        .await?;
    let published = documents
        .iter()
        .map(|document| document.document_type.as_str())
        .collect::<Vec<_>>();
    let missing = required
        .iter()
        .filter(|document_type| !published.contains(&document_type.as_str()))
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Err(InvalidInput::new()
            .with(
                "stage",
                format!(
                    "Publish all required documents before completing this stage: {}.",
                    missing
                        .iter()
                        .map(|document| document.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            )
            .into());
    }

    let next = next_stage(stages, stage);
    let (completion_status, next_stage_status) = stage_statuses(stage, &procurement.procurement_mode, next.as_deref());
    let next_stage_name = next
        .as_deref()
        .and_then(|next| stages.iter().find(|config| config["id"] == next))
        .and_then(|config| config["name"].as_str());
    let transition = TransitionProcurementStage {
        procurement: procurement.clone(),
        stage: stage.to_owned(),
        action: "complete".to_owned(),
        reason: None,
        completion_status: Some(completion_status.to_owned()),
        next_stage: next.clone(),
        next_stage_status: next_stage_status.map(str::to_owned),
        document_count: documents.len() as i32,
        user_address: user.blockchain_address.clone().unwrap_or_else(|| user.email.clone()),
        user_name: user.name.clone(),
        user_id: Some(user.id),
    };
    let job_id = queue_transition(&mut procurement, transition).await?;
    audit_logs::record(
        "procurement.stage_completed",
        Some("procurement"),
        Some(&procurement.pr_number),
        None,
        Some(serde_json::json!({"stage": stage, "job_id": job_id, "document_count": documents.len()})),
    )
    .await;

    Ok((
        StatusCode::ACCEPTED,
        Json(serde_json::json!({
            "job_id": job_id,
            "status": "pending",
            "next_stage": next,
            "next_stage_name": next_stage_name,
        })),
    )
        .into_response())
}

pub async fn skip(
    Authenticated(user): Authenticated<User>,
    Params((pr_number, stage)): Params<(String, String)>,
    Valid(input): Valid<SkipProcurementStage>,
) -> laravel::Result<Response> {
    skip_stage(&user, &pr_number, &stage, input).await
}

async fn skip_stage(
    user: &User,
    pr_number: &str,
    stage: &str,
    input: SkipProcurementStage,
) -> laravel::Result<Response> {
    let mut procurement = find_procurement(pr_number).await?;
    authorize_stage_action(user, &procurement, stage).await?;

    let workflow = active_workflow(&procurement.procurement_mode).await?;
    let stage_config = workflow["stages"]
        .as_array()
        .and_then(|stages| stages.iter().find(|config| config["id"] == stage))
        .ok_or_else(|| laravel::abort(404))?;
    if stage_config["optional"] != true {
        return Err(InvalidInput::new()
            .with("stage", "Only optional workflow stages can be skipped.")
            .into());
    }

    let reason = input
        .reason
        .unwrap_or_else(|| "Stage marked as optional and skipped by user.".to_owned());
    let transition = TransitionProcurementStage {
        procurement: procurement.clone(),
        stage: stage.to_owned(),
        action: "skip".to_owned(),
        reason: Some(reason.clone()),
        completion_status: None,
        next_stage: None,
        next_stage_status: None,
        document_count: 0,
        user_address: user.blockchain_address.clone().unwrap_or_else(|| user.email.clone()),
        user_name: user.name.clone(),
        user_id: Some(user.id),
    };
    let job_id = queue_transition(&mut procurement, transition).await?;
    audit_logs::record(
        "procurement.stage_skipped",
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

async fn queue_transition(
    procurement: &mut Procurement,
    transition: TransitionProcurementStage,
) -> laravel::Result<String> {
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

    Ok(job_id)
}

async fn find_procurement(pr_number: &str) -> laravel::Result<Procurement> {
    Procurement::query()
        .filter(Procurement::pr_number.eq(pr_number))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

async fn authorize_stage_action(user: &User, procurement: &Procurement, stage: &str) -> laravel::Result<()> {
    user.authorize(ProcurementPolicy::manage_stage, procurement).await?;
    if procurement.current_stage.as_deref() != Some(stage) {
        return Err(laravel::abort(409));
    }
    if procurement.blockchain_write_status == "pending" {
        return Err(laravel::abort(409));
    }

    Ok(())
}

async fn active_workflow(mode: &str) -> laravel::Result<Value> {
    workflow::active_workflows()
        .await?
        .into_iter()
        .find(|item| item["mode"] == mode)
        .ok_or_else(|| laravel::abort(404))
}

fn next_stage(stages: &[Value], stage_id: &str) -> Option<String> {
    let index = stages.iter().position(|stage| stage["id"] == stage_id)?;
    stages.get(index + 1)?.get("id")?.as_str().map(str::to_owned)
}

fn stage_statuses(stage: &str, mode: &str, next_stage: Option<&str>) -> (&'static str, Option<&'static str>) {
    let completion = match stage {
        "procurement_initiation" => "procurement_initiated",
        "pre_procurement_conference" => "pre_procurement_conference_completed",
        "bidding_documents" => "bidding_documents_published",
        "request_for_quotation" => "quotations_received",
        "pre_bid_conference" => "pre_bid_conference_completed",
        "supplemental_bid_bulletin" => "supplemental_bulletins_completed",
        "bid_opening" => "bids_opened",
        "abstract_of_quotations" => "abstract_prepared",
        "bid_evaluation" => "bids_evaluated",
        "post_qualification" => "post_qualification_verified",
        "bac_resolution" => "resolution_recorded",
        "notice_of_award" => "awarded",
        "performance_bond_contract_and_po" => "performance_bond_contract_and_po_recorded",
        "notice_to_proceed" => "ntp_recorded",
        "monitoring" => "monitoring_completed",
        "completion" => "completion_documents_uploaded",
        "completed" => "completed",
        _ => "stage_completed",
    };
    let Some(next) = next_stage else {
        return (completion, None);
    };
    let next_status = match next {
        "procurement_initiation" | "pre_procurement_conference" | "request_for_quotation" => "procurement_submitted",
        "bidding_documents" => "pre_procurement_conference_completed",
        "pre_bid_conference" => "bidding_documents_published",
        "supplemental_bid_bulletin" => "pre_bid_conference_completed",
        "bid_opening" => "supplemental_bulletins_completed",
        "abstract_of_quotations" => "quotations_received",
        "bid_evaluation" => "bids_opened",
        "post_qualification" => "bids_evaluated",
        "bac_resolution"
            if matches!(
                mode,
                "small_value_procurement"
                    | "direct_contracting"
                    | "repeat_order"
                    | "direct_sales"
                    | "direct_procurement_for_sti"
            ) =>
        {
            "abstract_prepared"
        }
        "bac_resolution" => "post_qualification_verified",
        "notice_of_award" => "resolution_recorded",
        "performance_bond_contract_and_po" => "awarded",
        "notice_to_proceed" => "performance_bond_contract_and_po_recorded",
        "monitoring" => "ntp_recorded",
        "completion" => "monitoring_completed",
        "completed" => "completed",
        _ => "procurement_submitted",
    };
    (completion, Some(next_status))
}
