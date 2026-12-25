use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::{InvalidInput, Valid};
use serde_json::json;

use crate::jobs::publish_procurement::PublishProcurement;
use crate::models::{Procurement, ProcurementPolicy, User};
use crate::services::{audit_logs, blockchain_jobs, workflow};

#[laravel::input]
#[validate(authenticated)]
pub struct InitiateProcurement {
    #[validate(
        required,
        regex(r"\APR-[0-9]{4}-[0-9]{3}-[0-9]{4}\z"),
        max_length(100),
        unique(Procurement::pr_number)
    )]
    pr_number: String,
    #[validate(required, max_length(100))]
    app_reference: String,
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required, max_length(5000))]
    description: String,
    #[validate(max_length(5000))]
    other_description: Option<String>,
    #[validate(required, min_value(0), max_value(999999999999))]
    abc_amount: Decimal,
    #[validate(required, max_length(255))]
    funding_source: String,
    #[validate(max_length(255))]
    other_funding_source: Option<String>,
    #[validate(required)]
    category: String,
    #[validate(required)]
    procurement_mode: String,
    negotiated_procurement_type: Option<String>,
    #[validate(required, max_length(255))]
    office: String,
    #[validate(max_length(255))]
    end_user: Option<String>,
    #[validate(max_length(255))]
    other_end_user: Option<String>,
    #[validate(required, max_length(255))]
    prepared_by: String,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ProcurementPolicy::initiate, ()).await?;

    let categories = vec![
        json!({ "value": "goods", "label": "Goods", "description": "Items, supplies, materials, equipment, furniture, stationery, and personal property." }),
        json!({ "value": "services", "label": "General Support Services", "description": "Repair, maintenance, trucking, hauling, janitorial, security, and related services." }),
        json!({ "value": "infrastructure_projects", "label": "Infrastructure Projects", "description": "Construction, improvement, rehabilitation, repair, and maintenance of public infrastructure." }),
        json!({ "value": "consulting_services", "label": "Consulting Services", "description": "External technical and professional expertise, advisory, feasibility, design, and supervision services." }),
    ];
    let modes: Vec<_> = workflow::defaults()
        .iter()
        .map(|mode| {
            let value = mode["mode"].as_str().unwrap_or_default();
            let threshold = match value {
                "direct_acquisition" => Some(200000),
                "small_value_procurement" => Some(400000),
                _ => None,
            };
            json!({
                "value": value,
                "label": mode["name"],
                "description": mode["description"],
                "threshold": threshold,
                "requires_philgeps": matches!(value, "competitive_bidding" | "limited_source_bidding" | "competitive_dialogue" | "unsolicited_offer_with_bid_matching"),
                "requires_bac_resolution": matches!(value, "direct_contracting" | "negotiated_procurement" | "direct_sales" | "direct_procurement_for_sti"),
            })
        })
        .collect();
    let negotiated_procurement_types = vec![
        ("two_failed_biddings", "Two Failed Biddings"),
        ("emergency_cases", "Emergency Cases"),
        ("take_over_of_contracts", "Take-over of Contracts"),
        ("agency_to_agency", "Agency-to-Agency"),
        ("lease_of_real_property", "Lease of Real Property and Venue"),
        ("ngo_participation", "NGO Participation"),
        ("community_participation", "Community Participation"),
        (
            "direct_retail_purchase",
            "Direct Retail Purchase of POL Products and Online Subscriptions",
        ),
    ];
    let negotiated_procurement_types: Vec<_> = negotiated_procurement_types
        .into_iter()
        .map(|(value, label)| json!({ "value": value, "label": label }))
        .collect();

    Ok(inertia::render(
        "bac-secretariat/procurement-initiation",
        props! { categories, procurementModes => modes, negotiatedProcurementTypes => negotiated_procurement_types },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<InitiateProcurement>,
) -> laravel::Result<Response> {
    user.authorize(ProcurementPolicy::initiate, ()).await?;
    let mut errors = InvalidInput::new();
    let valid_category = matches!(
        input.category.as_str(),
        "goods" | "services" | "infrastructure_projects" | "consulting_services"
    );
    let valid_mode = workflow::mode_definition(&input.procurement_mode).is_some();
    if !valid_category {
        errors.add("category", "Choose a valid procurement category.");
    }
    if !valid_mode {
        errors.add("procurement_mode", "Choose a valid procurement mode.");
    }

    match input.procurement_mode.as_str() {
        "direct_acquisition" if input.abc_amount > decimal("200000") => {
            errors.add("procurement_mode", "Direct Acquisition has a maximum ABC of ₱200,000.");
        }
        "small_value_procurement" if input.abc_amount > decimal("400000") => {
            errors.add(
                "procurement_mode",
                "Small Value Procurement has a maximum ABC of ₱400,000 for this municipality.",
            );
        }
        _ => {}
    }

    if input.procurement_mode == "negotiated_procurement" {
        if input
            .negotiated_procurement_type
            .as_deref()
            .is_none_or(|value| !is_negotiated_type(value))
        {
            errors.add(
                "negotiated_procurement_type",
                "Choose a valid negotiated procurement type.",
            );
        }
    } else if input.negotiated_procurement_type.is_some() {
        errors.add(
            "negotiated_procurement_type",
            "This field is only used for Negotiated Procurement.",
        );
    }
    if input.description == "Other" && input.other_description.as_deref().is_none_or(str::is_empty) {
        errors.add("other_description", "Describe the procurement requirement.");
    }
    if input.funding_source == "Other Sources" && input.other_funding_source.as_deref().is_none_or(str::is_empty) {
        errors.add("other_funding_source", "Describe the funding source.");
    }
    if input.end_user.as_deref() == Some("Other") && input.other_end_user.as_deref().is_none_or(str::is_empty) {
        errors.add("other_end_user", "Specify the end user.");
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    let initiated_at = laravel::now();
    let procurement = create!(Procurement {
        pr_number: &input.pr_number,
        app_reference: Some(input.app_reference),
        title: &input.title,
        description: Some(input.description),
        other_description: input.other_description,
        category: &input.category,
        procurement_mode: &input.procurement_mode,
        negotiated_procurement_type: input.negotiated_procurement_type,
        office: Some(input.office),
        end_user: input.end_user,
        fund_source: Some(input.funding_source),
        prepared_by: Some(input.prepared_by),
        abc_amount: input.abc_amount,
        user_id: Some(user.id.to_string()),
        user_address: user.blockchain_address.clone(),
        current_stage: Some("procurement_initiation".to_owned()),
        current_status: Some("pending".to_owned()),
        initiated_at: Some(initiated_at),
        blockchain_write_status: "pending",
        ..
    })
    .await?;

    let mut procurement = procurement;
    let job_id = PublishProcurement {
        procurement: procurement.clone(),
        user_name: user.name.clone(),
        user_id: Some(user.id),
    }
    .dispatch()
    .await?
    .expect("non-unique jobs are always queued")
    .to_string();
    laravel::model::update!(procurement {
        job_id: Some(job_id.clone())
    })
    .await?;
    if let Err(error) = blockchain_jobs::start(&job_id, procurement.id).await {
        tracing::warn!(%error, %job_id, "Failed to initialize blockchain job status");
    }
    audit_logs::record(
        "procurement.initiated",
        Some("procurement"),
        Some(&procurement.pr_number),
        None,
        Some(json!({
            "title": procurement.title,
            "procurement_mode": procurement.procurement_mode,
            "abc_amount": procurement.abc_amount.to_string(),
            "job_id": job_id,
        })),
    )
    .await;

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({ "job_id": job_id, "status": "pending", "pr_number": input.pr_number })),
    )
        .into_response())
}

fn decimal(value: &str) -> Decimal {
    value.parse().expect("procurement thresholds are valid decimals")
}

fn is_negotiated_type(value: &str) -> bool {
    matches!(
        value,
        "two_failed_biddings"
            | "emergency_cases"
            | "take_over_of_contracts"
            | "agency_to_agency"
            | "lease_of_real_property"
            | "ngo_participation"
            | "community_participation"
            | "direct_retail_purchase"
    )
}
