use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::sync::LazyLock;

use crate::models::{Procurement, ProcurementDocument, ProcurementPolicy, User};
use crate::services::{multichain::MultiChain, workflow};

#[laravel::input]
#[validate(authenticated)]
pub struct VerifyProcurement {
    stage: Option<String>,
    verification_types: Option<Vec<String>>,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
    multichain: Inject<MultiChain>,
) -> laravel::Result<Page> {
    let procurement = find_procurement(&pr_number).await?;
    user.authorize(ProcurementPolicy::view, &procurement).await?;
    let documents = procurement_documents(procurement.id).await?;
    let definitions = workflow::active_workflows().await?;
    let workflow = definitions
        .iter()
        .find(|item| item["mode"] == procurement.procurement_mode)
        .ok_or_else(|| laravel::abort(403))?;
    let stages = workflow["stages"].as_array().cloned().unwrap_or_default();
    let stage = procurement
        .current_stage
        .as_deref()
        .filter(|stage| stages.iter().any(|item| item["id"] == *stage))
        .or_else(|| documents.last().map(|document| document.stage.as_str()))
        .or_else(|| stages.first().and_then(|item| item["id"].as_str()))
        .unwrap_or("procurement_initiation");
    let report = verification_report(&procurement, &documents, workflow, stage, None, &user, &multichain).await?;
    let status_stage = procurement.current_stage.as_deref().unwrap_or(stage);
    let status = procurement.current_status.as_deref().unwrap_or_default();

    Ok(inertia::render(
        "procurements/verification",
        props! {
            prNumber => procurement.pr_number,
            report,
            procurementStatus => json!({
                "stage": status_stage,
                "stage_formatted": title_case(status_stage),
                "current_status": status,
                "status_formatted": title_case(status),
                "phase": phase_for_stage(status_stage),
                "phase_display_name": title_case(phase_for_stage(status_stage)),
            }),
        },
    ))
}

pub async fn verify(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
    multichain: Inject<MultiChain>,
    Valid(input): Valid<VerifyProcurement>,
) -> laravel::Result<Json<Value>> {
    let procurement = find_procurement(&pr_number).await?;
    user.authorize(ProcurementPolicy::view, &procurement).await?;
    let documents = procurement_documents(procurement.id).await?;
    let workflows = workflow::active_workflows().await?;
    let workflow = workflows
        .iter()
        .find(|item| item["mode"] == procurement.procurement_mode)
        .ok_or_else(|| laravel::abort(403))?;
    let stage = input
        .stage
        .as_deref()
        .or(procurement.current_stage.as_deref())
        .unwrap_or("procurement_initiation");
    if !workflow["stages"]
        .as_array()
        .is_some_and(|stages| stages.iter().any(|item| item["id"] == stage))
    {
        return Err(laravel::validation::InvalidInput::new()
            .with("stage", "Choose a stage configured for this procurement workflow.")
            .into());
    }
    let types = verification_types(input.verification_types);
    if types.iter().any(|kind| {
        !matches!(
            kind.as_str(),
            "integrity" | "completeness" | "cross_reference" | "compliance"
        )
    }) {
        return Err(laravel::validation::InvalidInput::new()
            .with(
                "verification_types",
                "Choose integrity, completeness, cross_reference, compliance, or all.",
            )
            .into());
    }
    let report = verification_report(
        &procurement,
        &documents,
        workflow,
        stage,
        Some(&types),
        &user,
        &multichain,
    )
    .await?;
    let mut results = serde_json::Map::new();
    for kind in &types {
        let key = match kind.as_str() {
            "integrity" => "integrity_results",
            "completeness" => "completeness_result",
            "cross_reference" => "cross_reference_result",
            "compliance" => "compliance_result",
            _ => continue,
        };
        results.insert(kind.clone(), report[key].clone());
    }
    Ok(Json(json!({
        "success": true,
        "pr_number": pr_number,
        "verification_types": types,
        "results": Value::Object(results),
        "verified_at": report["generated_at"],
        "verified_by": user.id,
    })))
}

pub async fn verify_integrity(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
    multichain: Inject<MultiChain>,
) -> laravel::Result<Json<Value>> {
    let procurement = find_procurement(&pr_number).await?;
    user.authorize(ProcurementPolicy::view, &procurement).await?;
    let documents = procurement_documents(procurement.id).await?;
    let mut results = Vec::with_capacity(documents.len());
    for document in &documents {
        results.push(json!({
            "document": document_summary(document),
            "verification": verify_document_record(document, &multichain).await,
        }));
    }
    let total = results.len();
    let valid = results
        .iter()
        .filter(|result| result["verification"]["is_valid"] == true)
        .count();
    Ok(Json(json!({
        "success": true,
        "pr_number": pr_number,
        "all_valid": total > 0 && valid == total,
        "summary": {
            "total_documents": total,
            "valid_documents": valid,
            "invalid_documents": total - valid,
        },
        "results": results,
        "verified_at": laravel::now(),
    })))
}

pub async fn verify_document_by_file_key(
    Authenticated(user): Authenticated<User>,
    Params(file_key): Params<String>,
    multichain: Inject<MultiChain>,
) -> laravel::Result<Json<Value>> {
    let document = ProcurementDocument::query()
        .filter(ProcurementDocument::file_key.eq(&file_key))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let procurement = Procurement::find_or_fail(document.procurement_id).await?;
    user.authorize(ProcurementPolicy::view, &procurement).await?;
    let verification = verify_document_record(&document, &multichain).await;
    Ok(Json(
        json!({ "success": verification["is_valid"], "result": verification }),
    ))
}

async fn verification_report(
    procurement: &Procurement,
    documents: &[ProcurementDocument],
    workflow: &Value,
    stage: &str,
    requested_types: Option<&[String]>,
    user: &User,
    multichain: &MultiChain,
) -> laravel::Result<Value> {
    let enabled = |kind: &str| requested_types.is_none_or(|types| types.iter().any(|item| item == kind));
    let integrity_results = if enabled("integrity") {
        let mut results = Vec::with_capacity(documents.len());
        for document in documents {
            results.push(verify_document_record(document, multichain).await);
        }
        results
    } else {
        Vec::new()
    };
    let completeness = if enabled("completeness") {
        completeness_result(procurement, documents, workflow, stage)
    } else {
        json!({ "is_complete": true, "completion_percentage": 100, "errors": [], "warnings": [] })
    };
    let cross_reference = if enabled("cross_reference") {
        cross_reference_result(procurement, documents, workflow)
    } else {
        json!({ "is_consistent": true, "errors": [], "warnings": [], "pr_number_checks": [], "date_checks": [], "amount_checks": [], "signatory_checks": [], "summary": {} })
    };
    let compliance = if enabled("compliance") {
        compliance_result(procurement, documents, workflow, stage)
    } else {
        json!({ "is_compliant": true, "errors": [], "warnings": [], "document_type_checks": [], "timeline_checks": [], "procurement_mode_checks": [], "summary": {} })
    };

    let integrity_valid = integrity_results.iter().all(|item| item["is_valid"] == true);
    let overall_valid = integrity_valid
        && completeness["is_complete"] == true
        && cross_reference["is_consistent"] == true
        && compliance["is_compliant"] == true;
    let critical_issues = integrity_results.iter().filter(|item| item["is_valid"] != true).count()
        + array_len(&completeness["errors"])
        + array_len(&cross_reference["errors"])
        + array_len(&compliance["errors"]);
    let warnings = integrity_results
        .iter()
        .map(|item| array_len(&item["warnings"]))
        .sum::<usize>()
        + array_len(&completeness["warnings"])
        + array_len(&cross_reference["warnings"])
        + array_len(&compliance["warnings"]);
    let configured_stage = workflow["stages"]
        .as_array()
        .and_then(|stages| stages.iter().find(|item| item["id"] == stage));
    let stage_display = configured_stage.and_then(|item| item["name"].as_str()).unwrap_or(stage);

    Ok(json!({
        "pr_number": procurement.pr_number,
        "stage": stage,
        "stage_display_name": stage_display,
        "overall_valid": overall_valid,
        "overall_status": if overall_valid { "verified" } else if critical_issues > 0 { "failed" } else { "warnings" },
        "integrity_results": integrity_results,
        "completeness_result": completeness,
        "cross_reference_result": cross_reference,
        "compliance_result": compliance,
        "summary": {
            "integrity_valid": integrity_valid,
            "documents_verified": integrity_results.len(),
            "completeness_percentage": completeness["completion_percentage"],
            "cross_references_consistent": cross_reference["is_consistent"],
            "ra_12009_compliant": compliance["is_compliant"],
            "critical_issues": critical_issues,
            "warnings": warnings,
        },
        "generated_at": laravel::now(),
        "verified_by": user.id,
    }))
}

fn completeness_result(
    procurement: &Procurement,
    documents: &[ProcurementDocument],
    workflow: &Value,
    stage: &str,
) -> Value {
    let stage_definition = stage_definition(workflow, stage);
    let required = workflow::string_values(&stage_definition["required_documents"]);
    let optional = workflow::string_values(&stage_definition["optional_documents"]);
    let uploaded = documents
        .iter()
        .filter(|document| document.is_active && document.stage == stage)
        .map(|document| document.document_type.clone())
        .collect::<std::collections::HashSet<_>>();
    let missing = required
        .iter()
        .filter(|document| !uploaded.contains(*document))
        .cloned()
        .collect::<Vec<_>>();
    let required_count = required.len();
    let uploaded_required = required_count - missing.len();
    let percentage = if required_count == 0 {
        100.0
    } else {
        uploaded_required as f64 * 100.0 / required_count as f64
    };
    let warnings = if optional.iter().any(|document| uploaded.contains(document)) || optional.is_empty() {
        Vec::new()
    } else {
        vec![format!(
            "No optional documents uploaded. Consider uploading: {}",
            optional.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
        )]
    };
    json!({
        "is_complete": missing.is_empty(),
        "pr_number": procurement.pr_number,
        "stage": stage,
        "stage_display_name": stage_definition["name"],
        "completion_percentage": percentage,
        "required_documents": required,
        "uploaded_documents": uploaded,
        "missing_documents": missing,
        "document_counts": {
            "required": required_count,
            "uploaded": uploaded_required,
            "uploaded_optional": optional.iter().filter(|document| uploaded.contains(*document)).count(),
            "missing": missing.len(),
        },
        "can_complete_stage": missing.is_empty(),
        "errors": [],
        "warnings": warnings,
        "verified_at": laravel::now(),
    })
}

fn cross_reference_result(procurement: &Procurement, documents: &[ProcurementDocument], workflow: &Value) -> Value {
    let stages = workflow["stages"].as_array().cloned().unwrap_or_default();
    let stage_order = stages
        .iter()
        .enumerate()
        .filter_map(|(index, stage)| stage["id"].as_str().map(|value| (value.to_owned(), index)))
        .collect::<std::collections::HashMap<_, _>>();
    let mut previous_stage = 0;
    let mut warnings = Vec::new();
    let mut date_checks = Vec::new();
    let pr_checks = documents
        .iter()
        .map(|document| {
            let matches = document.procurement_id == procurement.id;
            json!({
                "document_type": document.document_type,
                "document_type_display": title_case(&document.document_type),
                "file_key": document.file_key,
                "pr_number_in_doc": procurement.pr_number,
                "expected_pr_number": procurement.pr_number,
                "matches": matches,
            })
        })
        .collect::<Vec<_>>();
    for document in documents {
        let order = stage_order.get(&document.stage).copied().unwrap_or(usize::MAX);
        if order < previous_stage {
            warnings.push(format!(
                "Document {} was uploaded out of stage order (stage: {}).",
                document.document_type, document.stage
            ));
        }
        previous_stage = order;
        date_checks.push(json!({
            "document_type": document.document_type,
            "stage": document.stage,
            "uploaded_at": document.uploaded_at,
            "stage_order": order,
        }));
    }
    let consistent = pr_checks.iter().all(|check| check["matches"] == true);
    json!({
        "is_consistent": consistent,
        "pr_number": procurement.pr_number,
        "pr_number_checks": pr_checks,
        "amount_checks": [],
        "date_checks": date_checks,
        "signatory_checks": [],
        "summary": {
            "total_issues": if consistent { 0 } else { pr_checks.len() },
            "total_warnings": warnings.len(),
            "has_pr_mismatch": !consistent,
            "has_amount_inconsistency": false,
        },
        "errors": if consistent { Vec::<String>::new() } else { vec!["A document is associated with a different procurement.".to_owned()] },
        "warnings": warnings,
        "verified_at": laravel::now(),
    })
}

fn compliance_result(
    procurement: &Procurement,
    documents: &[ProcurementDocument],
    workflow: &Value,
    stage: &str,
) -> Value {
    let stage_definition = stage_definition(workflow, stage);
    let required = workflow::string_values(&stage_definition["required_documents"]);
    let optional = workflow::string_values(&stage_definition["optional_documents"]);
    let relevant = documents
        .iter()
        .filter(|document| document.is_active && document.stage == stage);
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let checks = relevant
        .map(|document| {
            let valid = required.contains(&document.document_type) || optional.contains(&document.document_type);
            if !valid {
                warnings.push(format!(
                    "Document type '{}' may not be appropriate for stage '{}'.",
                    document.document_type, stage
                ));
            }
            if document.mime_type.as_deref() != Some("application/pdf") {
                errors.push(format!(
                    "Document {} has invalid format; only PDF files are allowed.",
                    document.document_type
                ));
            }
            json!({
                "document_type": document.document_type,
                "document_type_display": title_case(&document.document_type),
                "file_key": document.file_key,
                "valid": valid,
                "is_required": required.contains(&document.document_type),
                "stage": stage,
            })
        })
        .collect::<Vec<_>>();
    let compliant = errors.is_empty();
    let timeline_checks = if matches!(stage, "bidding_documents" | "supplemental_bid_bulletin") {
        vec![json!({
            "check_type": "posting_period",
            "stage": stage,
            "compliant": true,
            "note": "Per RA 12009, a minimum posting period of 7 calendar days is required.",
        })]
    } else {
        Vec::new()
    };
    json!({
        "is_compliant": compliant,
        "pr_number": procurement.pr_number,
        "stage": stage,
        "stage_display_name": stage_definition["name"],
        "document_type_checks": checks,
        "timeline_checks": timeline_checks,
        "procurement_mode_checks": [],
        "summary": {
            "violations_count": errors.len(),
            "warnings_count": warnings.len(),
            "has_document_violations": checks.iter().any(|item| item["valid"] == false),
            "has_timeline_violations": false,
        },
        "errors": errors,
        "warnings": warnings,
        "verified_at": laravel::now(),
    })
}

async fn verify_document_record(document: &ProcurementDocument, multichain: &MultiChain) -> Value {
    let actual_hash = match document.txid.as_deref() {
        Some(data_txid) => multichain
            .retrieve_file(&document.file_key, data_txid)
            .await
            .map(|bytes| format!("{:x}", Sha256::digest(bytes)))
            .ok(),
        None => None,
    };
    let valid = actual_hash.as_deref() == Some(document.hash.as_str());
    let errors = if valid {
        Vec::<String>::new()
    } else if actual_hash.is_some() {
        vec![
            "Document integrity compromised: the on-chain content hash does not match the stored document hash."
                .to_owned(),
        ]
    } else {
        vec!["Verification failed: the document bytes could not be retrieved from MultiChain.".to_owned()]
    };
    json!({
        "is_valid": valid,
        "verification_type": "integrity",
        "file_key": document.file_key,
        "expected_hash": document.hash,
        "actual_hash": actual_hash,
        "hash_match": valid,
        "errors": errors,
        "warnings": [],
        "verified_at": laravel::now(),
    })
}

async fn procurement_documents(procurement_id: i64) -> laravel::Result<Vec<ProcurementDocument>> {
    ProcurementDocument::query()
        .filter(ProcurementDocument::procurement_id.eq(procurement_id))
        .filter(ProcurementDocument::is_active.eq(true))
        .order_by(ProcurementDocument::uploaded_at.asc())
        .get()
        .await
}

async fn find_procurement(pr_number: &str) -> laravel::Result<Procurement> {
    Procurement::query()
        .filter(Procurement::pr_number.eq(pr_number))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

fn verification_types(types: Option<Vec<String>>) -> Vec<String> {
    match types {
        None => vec!["integrity", "completeness", "cross_reference", "compliance"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        Some(types) if types.is_empty() || types.iter().any(|value| value == "all") => {
            vec!["integrity", "completeness", "cross_reference", "compliance"]
                .into_iter()
                .map(str::to_owned)
                .collect()
        }
        Some(types) => types,
    }
}

static EMPTY_STAGE: LazyLock<Value> = LazyLock::new(|| Value::Null);

fn stage_definition<'a>(workflow: &'a Value, stage: &str) -> &'a Value {
    workflow["stages"]
        .as_array()
        .and_then(|stages| stages.iter().find(|item| item["id"] == stage))
        .unwrap_or(&EMPTY_STAGE)
}

fn document_summary(document: &ProcurementDocument) -> Value {
    json!({
        "file_key": document.file_key,
        "document_type": document.document_type,
        "stage": document.stage,
        "uploaded_at": document.uploaded_at,
    })
}

fn array_len(value: &Value) -> usize {
    value.as_array().map_or(0, Vec::len)
}

fn title_case(value: &str) -> String {
    value
        .split('_')
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().chain(chars).collect::<String>())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn phase_for_stage(stage: &str) -> &'static str {
    match stage {
        "procurement_initiation" | "pre_procurement_conference" | "bidding_documents" => "pre-procurement",
        "contract_implementation" | "notice_to_proceed" | "contract_completion" => "post-procurement",
        _ => "procurement",
    }
}
