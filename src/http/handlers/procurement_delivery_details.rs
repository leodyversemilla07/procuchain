use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::{civil::Date, today};
use laravel::validation::{InvalidInput, Valid};
use serde_json::json;

use crate::jobs::publish_delivery_details::PublishDeliveryDetails;
use crate::models::{Procurement, ProcurementPolicy, User};
use crate::services::{audit_logs, blockchain_jobs};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateDeliveryDetails {
    #[validate(required, min_length(5), max_length(255))]
    delivery_location: String,
    #[validate(required, date)]
    delivery_date: Date,
    #[validate(required, min_value(1), max_value(365))]
    delivery_term_days: i32,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
    Valid(input): Valid<UpdateDeliveryDetails>,
) -> laravel::Result<Response> {
    let mut procurement = Procurement::query()
        .filter(Procurement::pr_number.eq(&pr_number))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    user.authorize(ProcurementPolicy::manage_stage, &procurement).await?;

    if procurement.current_stage.as_deref() != Some("notice_to_proceed")
        || procurement.blockchain_write_status == "pending"
    {
        return Err(laravel::abort(409));
    }
    if input.delivery_date <= today() {
        return Err(InvalidInput::new()
            .with("delivery_date", "Delivery date must be in the future.")
            .into());
    }

    let audit_values = json!({
        "delivery_location": input.delivery_location,
        "delivery_date": input.delivery_date.to_string(),
        "delivery_term_days": input.delivery_term_days,
    });
    let job_id = PublishDeliveryDetails {
        procurement: procurement.clone(),
        delivery_location: input.delivery_location,
        delivery_date: input.delivery_date,
        delivery_term_days: input.delivery_term_days,
        user_address: user.blockchain_address.clone().unwrap_or_else(|| user.email.clone()),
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
    audit_logs::record(
        "procurement.delivery_updated",
        Some("procurement"),
        Some(&procurement.pr_number),
        None,
        Some(audit_values),
    )
    .await;

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({ "job_id": job_id, "status": "pending" })),
    )
        .into_response())
}
