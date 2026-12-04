use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::queue::{Attempt, Queueable, job};
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::{Procurement, ProcurementMetadataCorrection};
use crate::services::{blockchain_jobs, multichain::MultiChain, notifications};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct CorrectedProcurementFields {
    pub title: Option<String>,
    pub description: Option<String>,
    pub abc_amount: Option<Decimal>,
    pub funding_source: Option<String>,
    pub category: Option<String>,
    pub procurement_mode: Option<String>,
    pub office: Option<String>,
    pub end_user: Option<String>,
    pub bac_resolution_number: Option<String>,
    pub bac_resolution_date: Option<Date>,
    pub philgeps_reference: Option<String>,
    pub philgeps_posting_date: Option<Date>,
    pub approved_by: Option<String>,
    pub approval_date: Option<Date>,
}

#[derive(Queueable)]
pub struct PublishProcurementCorrection {
    pub procurement: Procurement,
    pub corrected_fields: CorrectedProcurementFields,
    pub correction_type: String,
    pub reason: String,
    pub corrected_by: String,
    pub user_address: String,
    /// The user who submitted the correction, told when the write fails.
    pub user_id: Option<i64>,
}

#[job(
    name = "procurements.corrections.publish",
    tries = 3,
    backoff = [10.seconds(), 30.seconds()],
    timeout = 90.seconds(),
)]
impl PublishProcurementCorrection {
    pub async fn handle(self, attempt: &Attempt, multichain: Inject<MultiChain>) -> laravel::Result<()> {
        let procurement_id = self.procurement.id;
        let persisted_job_id = self.procurement.job_id.clone();
        let mut procurement = self.procurement;
        let corrected = self.corrected_fields;
        let now = laravel::now().timestamp();
        let original_values = json!({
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
        });
        let corrected_values = json!({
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
        });
        let changed_fields = changed_fields(&original_values, &corrected_values);
        let mut payload = json!({
            "pr_number": procurement.pr_number,
            "procurement_title": procurement.title,
            "correction_type": self.correction_type,
            "reason": self.reason,
            "corrected_by": self.corrected_by,
            "user_address": self.user_address,
            "timestamp": now.format("%Y-%m-%dT%H:%M:%S%:z"),
            "changed_fields": changed_fields,
        });
        let payload = payload.as_object_mut().expect("correction payload is an object");
        for field in [
            "title",
            "description",
            "abc_amount",
            "funding_source",
            "category",
            "procurement_mode",
            "office",
            "end_user",
            "delivery_location",
            "delivery_date",
            "delivery_term_days",
            "bac_resolution_number",
            "bac_resolution_date",
            "philgeps_reference",
            "philgeps_posting_date",
            "approved_by",
            "approval_date",
        ] {
            payload.insert(format!("original_{field}"), original_values[field].clone());
            payload.insert(format!("corrected_{field}"), corrected_values[field].clone());
        }
        let payload = Value::Object(payload.clone());
        let txid = multichain
            .publish(
                "procurement.metadata.corrections",
                &procurement.pr_number,
                json!({ "json": payload }),
            )
            .await?;

        create!(ProcurementMetadataCorrection {
            procurement_id: procurement.id,
            correction_type: &self.correction_type,
            reason: &self.reason,
            corrected_by: &self.corrected_by,
            user_address: Some(self.user_address),
            original_values,
            corrected_values: corrected_values.clone(),
            changed_fields,
            txid: Some(txid.clone()),
            is_blockchain_verified: false,
            has_breach: false,
            corrected_at: now,
            ..
        })
        .await?;

        if let Err(error) = blockchain_jobs::mark_retry_if_needed(
            attempt,
            persisted_job_id.as_deref(),
            procurement_id,
            "Retrying the blockchain write.",
        )
        .await
        {
            tracing::warn!(%error, "Failed to store retrying blockchain job status");
        }

        update!(procurement {
            title: corrected.title.unwrap_or(procurement.title.clone()),
            description: corrected.description.or(procurement.description.clone()),
            abc_amount: corrected.abc_amount.unwrap_or(procurement.abc_amount.clone()),
            fund_source: corrected.funding_source.or(procurement.fund_source.clone()),
            category: corrected.category.unwrap_or(procurement.category.clone()),
            procurement_mode: corrected
                .procurement_mode
                .unwrap_or(procurement.procurement_mode.clone()),
            office: corrected.office.or(procurement.office.clone()),
            end_user: corrected.end_user.or(procurement.end_user.clone()),
            bac_resolution_number: corrected
                .bac_resolution_number
                .or(procurement.bac_resolution_number.clone()),
            bac_resolution_date: corrected.bac_resolution_date.or(procurement.bac_resolution_date),
            philgeps_reference: corrected.philgeps_reference.or(procurement.philgeps_reference.clone()),
            philgeps_posting_date: corrected.philgeps_posting_date.or(procurement.philgeps_posting_date),
            approved_by: corrected.approved_by.or(procurement.approved_by.clone()),
            approval_date: corrected.approval_date.or(procurement.approval_date),
            blockchain_write_status: "done".to_owned(),
            blockchain_write_error: None::<String>,
        })
        .await?;

        let result = json!({
            "pr_number": procurement.pr_number,
            "txid": txid,
        });
        if let Err(error) =
            blockchain_jobs::complete_attempt(attempt, persisted_job_id.as_deref(), procurement_id, result).await
        {
            tracing::warn!(%error, "Failed to store completed correction job status");
        }

        Ok(())
    }

    pub async fn failed(self, error: &laravel::Error, attempt: &Attempt) -> laravel::Result<()> {
        let procurement_id = self.procurement.id;
        let persisted_job_id = self.procurement.job_id.clone();
        let pr_number = self.procurement.pr_number.clone();
        let user_id = self.user_id;
        let mut procurement = self.procurement;
        let message = error.to_string();
        update!(procurement {
            blockchain_write_status: "failed".to_owned(),
            blockchain_write_error: Some(message.chars().take(200).collect::<String>()),
        })
        .await?;

        if let Err(error) =
            blockchain_jobs::fail_attempt(attempt, persisted_job_id.as_deref(), procurement_id, &message).await
        {
            tracing::warn!(%error, "Failed to store failed correction job status");
        }

        if let Err(error) = notifications::blockchain_job_failed(
            user_id,
            "correct_procurement",
            &pr_number,
            persisted_job_id.as_deref().unwrap_or_default(),
            &message,
        )
        .await
        {
            tracing::warn!(%error, "Failed to notify the user about the failed blockchain job");
        }

        Ok(())
    }
}

fn changed_fields(original: &Value, corrected: &Value) -> Value {
    let fields = [
        ("title", "title"),
        ("description", "description"),
        ("abcAmount", "abc_amount"),
        ("fundingSource", "funding_source"),
        ("category", "category"),
        ("procurementMode", "procurement_mode"),
        ("office", "office"),
        ("endUser", "end_user"),
        ("bacResolutionNumber", "bac_resolution_number"),
        ("bacResolutionDate", "bac_resolution_date"),
        ("philgepsReference", "philgeps_reference"),
        ("philgepsPostingDate", "philgeps_posting_date"),
        ("approvedBy", "approved_by"),
        ("approvalDate", "approval_date"),
    ];
    let changed = fields
        .into_iter()
        .filter(|(_, key)| original[*key] != corrected[*key] && !corrected[*key].is_null())
        .map(|(field, key)| {
            (
                field.to_owned(),
                json!({ "original": original[key], "corrected": corrected[key] }),
            )
        })
        .collect::<serde_json::Map<_, _>>();
    Value::Object(changed)
}
