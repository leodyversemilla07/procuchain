use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::{civil::Date, today};
use laravel::validation::{InvalidInput, Valid};
use serde_json::{Value, json};

use crate::jobs::publish_procurement_correction::{CorrectedProcurementFields, PublishProcurementCorrection};
use crate::models::{
    Procurement, ProcurementDocument, ProcurementDocumentCorrection, ProcurementMetadataCorrection, ProcurementPolicy,
    User,
};
use crate::services::{audit_logs, blockchain_jobs, notifications};

#[laravel::input]
#[validate(authenticated)]
pub struct CorrectProcurementInput {
    #[validate(required, min_length(10), max_length(1000))]
    correction_reason: String,
    #[validate(min_length(5), max_length(255))]
    title: Option<String>,
    #[validate(min_length(10), max_length(2000))]
    description: Option<String>,
    #[validate(min_value(0), max_value(999999999.99))]
    abc_amount: Option<laravel::numeric::Decimal>,
    #[validate(min_length(2), max_length(255))]
    funding_source: Option<String>,
    #[validate(one_of(["goods", "services", "works"]))]
    category: Option<String>,
    #[validate(one_of([
        "competitive_bidding",
        "limited_source_bidding",
        "competitive_dialogue",
        "unsolicited_offer_with_bid_matching",
        "direct_contracting",
        "direct_acquisition",
        "repeat_order",
        "small_value_procurement",
        "negotiated_procurement",
        "direct_sales",
        "direct_procurement_for_sti"
    ]))]
    procurement_mode: Option<String>,
    #[validate(min_length(2), max_length(255))]
    office: Option<String>,
    #[validate(min_length(2), max_length(255))]
    end_user: Option<String>,
    #[validate(min_length(2), max_length(100))]
    bac_resolution_number: Option<String>,
    #[validate(date)]
    bac_resolution_date: Option<Date>,
    #[validate(min_length(2), max_length(100))]
    philgeps_reference: Option<String>,
    #[validate(date)]
    philgeps_posting_date: Option<Date>,
    #[validate(min_length(2), max_length(255))]
    approved_by: Option<String>,
    #[validate(date)]
    approval_date: Option<Date>,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
) -> laravel::Result<Page> {
    let procurement = find_procurement(&pr_number).await?;
    user.authorize(ProcurementPolicy::correct, &procurement).await?;
    let corrections = correction_history(procurement.id).await?;
    let latest = corrections.first();
    let correction_props: Vec<_> = corrections.iter().map(correction_summary).collect();
    let documents = ProcurementDocument::query()
        .filter(ProcurementDocument::procurement_id.eq(procurement.id))
        .filter(ProcurementDocument::is_active.eq(true))
        .order_by(ProcurementDocument::uploaded_at.desc())
        .get()
        .await?
        .iter()
        .map(|document| {
            json!({
                "id": document.id,
                "pr_number": procurement.pr_number,
                "file_name": document.filename,
                "file_size": document.file_size,
                "hash": document.hash,
                "document_type": document.document_type,
                "stage": document.stage,
                "blockchain_txid": document.txid,
                "blockchain_write_status": document.blockchain_write_status,
            })
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "procurements/procurement-corrections",
        props! {
            procurement => json!({
                "pr_number": procurement.pr_number,
                "title": procurement.title,
                "description": procurement.description,
                "abc_amount": procurement.abc_amount.to_string(),
                "funding_source": procurement.fund_source,
                "category": procurement.category,
                "procurement_mode": procurement.procurement_mode,
                "office": procurement.office,
                "end_user": procurement.end_user,
                "bac_resolution_number": procurement.bac_resolution_number,
                "bac_resolution_date": procurement.bac_resolution_date.map(|date| date.to_string()),
                "philgeps_reference": procurement.philgeps_reference,
                "philgeps_posting_date": procurement.philgeps_posting_date.map(|date| date.to_string()),
                "approved_by": procurement.approved_by,
                "approval_date": procurement.approval_date.map(|date| date.to_string()),
                "status": procurement.current_status,
                "has_corrections": !corrections.is_empty(),
                "latest_correction": latest.map(correction_summary),
            }),
            corrections => correction_props,
            documents,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
    Valid(input): Valid<CorrectProcurementInput>,
) -> laravel::Result<Redirect> {
    let mut procurement = find_procurement(&pr_number).await?;
    user.authorize(ProcurementPolicy::correct, &procurement).await?;
    if procurement.blockchain_write_status == "pending" {
        return Err(laravel::abort(409));
    }

    let mut errors = InvalidInput::new();
    if input.bac_resolution_number.is_some() != input.bac_resolution_date.is_some() {
        errors.add(
            if input.bac_resolution_number.is_some() {
                "bac_resolution_date"
            } else {
                "bac_resolution_number"
            },
            "BAC resolution number and date must be provided together.",
        );
    }
    if input.philgeps_reference.is_some() != input.philgeps_posting_date.is_some() {
        errors.add(
            if input.philgeps_reference.is_some() {
                "philgeps_posting_date"
            } else {
                "philgeps_reference"
            },
            "PhilGEPS reference and posting date must be provided together.",
        );
    }
    if input.approved_by.is_some() != input.approval_date.is_some() {
        errors.add(
            if input.approved_by.is_some() {
                "approval_date"
            } else {
                "approved_by"
            },
            "Approver and approval date must be provided together.",
        );
    }
    for (field, date) in [
        ("bac_resolution_date", input.bac_resolution_date),
        ("philgeps_posting_date", input.philgeps_posting_date),
        ("approval_date", input.approval_date),
    ] {
        if date.is_some_and(|value| value > today()) {
            errors.add(field, "The date cannot be in the future.");
        }
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    let corrected_fields = CorrectedProcurementFields {
        title: input.title,
        description: input.description,
        abc_amount: input.abc_amount,
        funding_source: input.funding_source,
        category: input.category,
        procurement_mode: input.procurement_mode,
        office: input.office,
        end_user: input.end_user,
        bac_resolution_number: input.bac_resolution_number,
        bac_resolution_date: input.bac_resolution_date,
        philgeps_reference: input.philgeps_reference,
        philgeps_posting_date: input.philgeps_posting_date,
        approved_by: input.approved_by,
        approval_date: input.approval_date,
    };
    let original_values = procurement_values(&procurement);
    let corrected_values = corrected_values(&procurement, &corrected_fields);
    let changed_fields = changed_fields(&original_values, &corrected_values);
    if changed_fields.as_object().is_none_or(serde_json::Map::is_empty) {
        return Err(InvalidInput::new()
            .with("correction", "At least one procurement field must change.")
            .into());
    }

    let correction_type = correction_type(&corrected_fields);
    let correction_reason = input.correction_reason.clone();
    let changed_field_names = changed_fields
        .as_object()
        .map(|changes| changes.keys().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    let job_id = PublishProcurementCorrection {
        procurement: procurement.clone(),
        corrected_fields,
        correction_type,
        reason: input.correction_reason,
        corrected_by: user.name.clone(),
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
        "procurement.corrected",
        Some("procurement"),
        Some(&procurement.pr_number),
        Some(original_values),
        Some(corrected_values),
    )
    .await;

    if let Err(error) = notifications::correction_submitted(
        &procurement.pr_number,
        &procurement.title,
        &user.name,
        &correction_reason,
        changed_field_names,
        None,
    )
    .await
    {
        tracing::warn!(%error, "Failed to notify reviewers about the correction");
    }

    Ok(Redirect::back().with("status", "Procurement correction submitted successfully."))
}

pub async fn history(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
) -> laravel::Result<Json<Value>> {
    let procurement = find_procurement(&pr_number).await?;
    user.authorize(ProcurementPolicy::correct, &procurement).await?;
    let corrections = correction_history(procurement.id).await?;
    let mut summaries = corrections.iter().map(correction_summary).collect::<Vec<_>>();
    let document_corrections = ProcurementDocumentCorrection::query()
        .filter(ProcurementDocumentCorrection::procurement_id.eq(procurement.id))
        .filter(ProcurementDocumentCorrection::blockchain_write_status.eq("done"))
        .get()
        .await?;
    summaries.extend(document_corrections.iter().map(document_correction_summary));
    summaries.sort_by(|left, right| right["timestamp"].as_str().cmp(&left["timestamp"].as_str()));
    Ok(Json(
        json!({ "success": true, "corrections": summaries, "count": summaries.len() }),
    ))
}

pub async fn check(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
) -> laravel::Result<Json<Value>> {
    let procurement = find_procurement(&pr_number).await?;
    user.authorize(ProcurementPolicy::correct, &procurement).await?;
    let corrections = correction_history(procurement.id).await?;
    Ok(Json(
        json!({ "success": true, "has_corrections": !corrections.is_empty(), "latest_correction": corrections.first().map(correction_summary) }),
    ))
}

async fn find_procurement(pr_number: &str) -> laravel::Result<Procurement> {
    Procurement::query()
        .filter(Procurement::pr_number.eq(pr_number))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

pub(crate) async fn correction_history(procurement_id: i64) -> laravel::Result<Vec<ProcurementMetadataCorrection>> {
    ProcurementMetadataCorrection::query()
        .filter(ProcurementMetadataCorrection::procurement_id.eq(procurement_id))
        .order_by(ProcurementMetadataCorrection::corrected_at.desc())
        .get()
        .await
}

pub(crate) fn correction_summary(correction: &ProcurementMetadataCorrection) -> Value {
    let changed_fields = correction
        .changed_fields
        .as_object()
        .map(|fields| fields.keys().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    json!({
        "timestamp": correction.corrected_at,
        "corrected_by": correction.corrected_by,
        "reason": correction.reason,
        "correction_type": correction.correction_type,
        "correction_type_display": correction.correction_type.replace('_', " "),
        "changed_fields": changed_fields,
        "txid": correction.txid,
        "metadata": correction.corrected_values,
    })
}

pub(crate) fn document_correction_summary(correction: &ProcurementDocumentCorrection) -> Value {
    json!({
        "txid": correction.txid,
        "timestamp": correction.corrected_at,
        "original_txid": correction.original_txid,
        "original_document_hash": correction.original_document_hash,
        "document_hash": correction.original_document_hash,
        "correction_type": correction.correction_type,
        "correction_type_display": correction.correction_type.replace('_', " "),
        "action": correction.action,
        "reason": correction.reason,
        "corrected_by": correction.corrected_by,
        "corrected_metadata": correction.corrected_metadata,
        "changed_fields": ["document"],
        "metadata": correction.corrected_metadata,
    })
}

fn procurement_values(procurement: &Procurement) -> Value {
    json!({
        "title": procurement.title,
        "description": procurement.description,
        "abc_amount": procurement.abc_amount.to_string(),
        "funding_source": procurement.fund_source,
        "category": procurement.category,
        "procurement_mode": procurement.procurement_mode,
        "office": procurement.office,
        "end_user": procurement.end_user,
        "delivery_location": procurement.delivery_location,
        "delivery_date": procurement.delivery_date.map(|date| date.to_string()),
        "delivery_term_days": procurement.delivery_term_days,
        "bac_resolution_number": procurement.bac_resolution_number,
        "bac_resolution_date": procurement.bac_resolution_date.map(|date| date.to_string()),
        "philgeps_reference": procurement.philgeps_reference,
        "philgeps_posting_date": procurement.philgeps_posting_date.map(|date| date.to_string()),
        "approved_by": procurement.approved_by,
        "approval_date": procurement.approval_date.map(|date| date.to_string()),
    })
}

fn corrected_values(procurement: &Procurement, corrected: &CorrectedProcurementFields) -> Value {
    json!({
        "title": corrected.title.as_ref().unwrap_or(&procurement.title),
        "description": corrected.description.as_ref().or(procurement.description.as_ref()),
        "abc_amount": corrected.abc_amount.as_ref().unwrap_or(&procurement.abc_amount).to_string(),
        "funding_source": corrected.funding_source.as_ref().or(procurement.fund_source.as_ref()),
        "category": corrected.category.as_ref().unwrap_or(&procurement.category),
        "procurement_mode": corrected.procurement_mode.as_ref().unwrap_or(&procurement.procurement_mode),
        "office": corrected.office.as_ref().or(procurement.office.as_ref()),
        "end_user": corrected.end_user.as_ref().or(procurement.end_user.as_ref()),
        "delivery_location": procurement.delivery_location,
        "delivery_date": procurement.delivery_date.map(|date| date.to_string()),
        "delivery_term_days": procurement.delivery_term_days,
        "bac_resolution_number": corrected.bac_resolution_number.as_ref().or(procurement.bac_resolution_number.as_ref()),
        "bac_resolution_date": corrected.bac_resolution_date.as_ref().or(procurement.bac_resolution_date.as_ref()).map(ToString::to_string),
        "philgeps_reference": corrected.philgeps_reference.as_ref().or(procurement.philgeps_reference.as_ref()),
        "philgeps_posting_date": corrected.philgeps_posting_date.as_ref().or(procurement.philgeps_posting_date.as_ref()).map(ToString::to_string),
        "approved_by": corrected.approved_by.as_ref().or(procurement.approved_by.as_ref()),
        "approval_date": corrected.approval_date.as_ref().or(procurement.approval_date.as_ref()).map(ToString::to_string),
    })
}

fn changed_fields(original: &Value, corrected: &Value) -> Value {
    let changes = original
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(field, old)| {
            let new = &corrected[*field];
            if *field == "abc_amount" {
                old.as_str().and_then(|value| value.parse::<Decimal>().ok())
                    != new.as_str().and_then(|value| value.parse::<Decimal>().ok())
            } else {
                new != *old
            }
        })
        .map(|(field, old)| (field.clone(), json!({ "original": old, "corrected": corrected[field] })))
        .collect::<serde_json::Map<_, _>>();
    Value::Object(changes)
}

fn correction_type(corrected: &CorrectedProcurementFields) -> String {
    if corrected.abc_amount.is_some() {
        "financial".to_owned()
    } else if corrected.bac_resolution_date.is_some()
        || corrected.philgeps_posting_date.is_some()
        || corrected.approval_date.is_some()
    {
        "dates".to_owned()
    } else if corrected.approved_by.is_some() {
        "approval".to_owned()
    } else {
        "metadata".to_owned()
    }
}
