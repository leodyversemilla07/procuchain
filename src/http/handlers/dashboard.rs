use std::collections::{HashMap, HashSet};

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Procurement, ProcurementArchive, ProcurementDocument, ProcurementStage, User};
use crate::services::workflow;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    render(&user).await
}

pub async fn admin(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    role_dashboard(&user, "admin").await
}

pub async fn bac_secretariat(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    role_dashboard(&user, "bac_secretariat").await
}

pub async fn bac_chairman(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    role_dashboard(&user, "bac_chairman").await
}

pub async fn hope(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    role_dashboard(&user, "hope").await
}

async fn role_dashboard(user: &User, role: &str) -> laravel::Result<Page> {
    if user.role.as_deref() != Some(role) {
        return Err(laravel::abort(403));
    }

    render(user).await
}

async fn render(user: &User) -> laravel::Result<Page> {
    let dashboard = dashboard_data(user).await?;
    let stats = dashboard.stats;
    let recent_procurements = dashboard.recent_procurements;
    let procurement_distribution = dashboard.procurement_distribution;
    let recent_activities = dashboard.recent_activities;
    let priority_actions = dashboard.priority_actions;
    let phase_statistics = dashboard.phase_statistics;
    let procurements_by_phase = dashboard.procurements_by_phase;
    let mode_statistics = dashboard.mode_statistics;

    let page_props = if user.role.as_deref() == Some("admin") {
        props! {
            stats,
            recentProcurements => recent_procurements,
            procurementDistribution => procurement_distribution,
            recentActivities => recent_activities,
            priorityActions => priority_actions,
            phaseStatistics => phase_statistics,
            procurementsByPhase => procurements_by_phase,
            modeStatistics => mode_statistics,
            analytics => inertia::defer(async move || -> laravel::Result<Value> {
                Ok(json!({
                    "user_activity": crate::services::dashboard_analytics::user_activity().await?,
                }))
            })
            .rescue(),
            error => Option::<String>::None,
        }
    } else {
        props! {
            stats,
            recentProcurements => recent_procurements,
            procurementDistribution => procurement_distribution,
            recentActivities => recent_activities,
            priorityActions => priority_actions,
            phaseStatistics => phase_statistics,
            procurementsByPhase => procurements_by_phase,
            modeStatistics => mode_statistics,
            error => Option::<String>::None,
        }
    };

    Ok(inertia::render("dashboard", page_props))
}

struct DashboardData {
    stats: Value,
    recent_procurements: Vec<Value>,
    procurement_distribution: Vec<Value>,
    recent_activities: Vec<Value>,
    priority_actions: Vec<Value>,
    phase_statistics: Value,
    procurements_by_phase: Value,
    mode_statistics: Value,
}

async fn dashboard_data(user: &User) -> laravel::Result<DashboardData> {
    let mut procurements = Procurement::query()
        .filter(Procurement::is_active.eq(true))
        .order_by(Procurement::initiated_at.desc())
        .order_by(Procurement::id.desc())
        .get()
        .await?;
    let archived_ids: HashSet<i64> = ProcurementArchive::query()
        .filter(ProcurementArchive::action.eq("archive"))
        .pluck(ProcurementArchive::procurement_id)
        .await?
        .into_iter()
        .collect();

    procurements.retain(|procurement| !archived_ids.contains(&procurement.id));

    let interacted_ids = if user.role.as_deref() == Some("bac_secretariat") {
        if let Some(address) = user.blockchain_address.as_deref() {
            ProcurementStage::query()
                .filter(ProcurementStage::user_address.eq(address))
                .pluck(ProcurementStage::procurement_id)
                .await?
                .into_iter()
                .collect::<HashSet<_>>()
        } else {
            HashSet::new()
        }
    } else {
        HashSet::new()
    };

    if user.role.as_deref() == Some("bac_secretariat") {
        let user_id = user.id.to_string();
        procurements.retain(|procurement| {
            procurement.user_id.as_deref() == Some(&user_id) || interacted_ids.contains(&procurement.id)
        });
    }

    let procurement_ids = procurements
        .iter()
        .map(|procurement| procurement.id)
        .collect::<Vec<_>>();
    let stages = if procurement_ids.is_empty() {
        Vec::new()
    } else {
        ProcurementStage::query()
            .filter(ProcurementStage::procurement_id.is_in(&procurement_ids))
            .order_by(ProcurementStage::entered_at.desc())
            .order_by(ProcurementStage::id.desc())
            .limit(50)
            .get()
            .await?
    };
    let total_documents = if procurement_ids.is_empty() {
        0
    } else {
        ProcurementDocument::query()
            .filter(ProcurementDocument::procurement_id.is_in(&procurement_ids))
            .filter(ProcurementDocument::is_active.eq(true))
            .count()
            .await?
    };

    let completed = procurements
        .iter()
        .filter(|procurement| matches!(procurement.current_stage.as_deref(), Some("completion" | "completed")))
        .count();
    let mut phase_groups = HashMap::<String, Vec<Value>>::new();
    let distribution = procurements
        .iter()
        .map(|procurement| {
            let stage_id = procurement.current_stage.as_deref().unwrap_or("unknown");
            let stage = stage_label(&procurement.procurement_mode, stage_id);
            let status = status_label(procurement.current_status.as_deref());
            let item = json!({
                "id": procurement.pr_number,
                "title": procurement.title,
                "stage": stage,
                "status": status,
                "procurement_mode": procurement.procurement_mode,
                "procurement_mode_label": mode_label(&procurement.procurement_mode),
            });
            if let Some(definition) = workflow::stage_definition(&procurement.procurement_mode, stage_id)
                && let Some(phase) = definition["phase"].as_str()
            {
                phase_groups.entry(phase.to_owned()).or_default().push(item.clone());
            }
            item
        })
        .collect::<Vec<_>>();
    let recent_procurements = distribution.iter().take(5).cloned().collect::<Vec<_>>();
    let mut phase_statistics = serde_json::Map::new();
    let mut procurements_by_phase = serde_json::Map::new();
    for (phase, title) in [
        ("pre_procurement", "Pre-Procurement (Planning & Preparation)"),
        ("procurement", "Procurement (Bidding & Evaluation)"),
        ("post_procurement", "Post-Procurement (Award & Implementation)"),
    ] {
        let group = phase_groups.remove(phase).unwrap_or_default();
        let count = group.len();
        phase_statistics.insert(
            phase.to_owned(),
            json!({
                "label": title.split(" (").next().unwrap_or(title),
                "count": count,
                "percentage": percentage(count, procurements.len()),
            }),
        );
        procurements_by_phase.insert(
            phase.to_owned(),
            json!({ "title": title, "count": count, "procurements": group }),
        );
    }
    phase_statistics.insert("total".to_owned(), json!(procurements.len()));

    let mut mode_counts = HashMap::<String, Vec<Value>>::new();
    let mut competitive = 0;
    let mut alternative = 0;
    let mut unknown = 0;
    for item in &distribution {
        let mode = item["procurement_mode"].as_str().unwrap_or("unknown").to_owned();
        mode_counts.entry(mode.clone()).or_default().push(item.clone());
        match mode_type(&mode) {
            Some(false) => competitive += 1,
            Some(true) => alternative += 1,
            None => unknown += 1,
        }
    }
    let mut mode_distribution = mode_counts
        .iter()
        .map(|(mode, items)| {
            json!({
                "mode": mode,
                "label": mode_label(mode),
                "count": items.len(),
                "percentage": percentage(items.len(), procurements.len()),
            })
        })
        .collect::<Vec<_>>();
    mode_distribution.sort_by_key(|item| std::cmp::Reverse(item["count"].as_u64().unwrap_or_default()));
    let mut by_mode = mode_counts
        .into_iter()
        .map(|(mode, items)| {
            json!({
                "mode": mode,
                "label": mode_label(&mode),
                "count": items.len(),
                "procurements": items,
            })
        })
        .collect::<Vec<_>>();
    by_mode.sort_by_key(|item| std::cmp::Reverse(item["count"].as_u64().unwrap_or_default()));
    let mode_statistics = json!({
        "distribution": mode_distribution,
        "type_breakdown": {
            "competitive": {
                "label": "Competitive Bidding Modes",
                "description": "Public Bidding, Limited Source Bidding, and other competitive modes.",
                "ngpa_reference": "IRR Sections 27-30",
                "count": competitive,
                "percentage": percentage(competitive, procurements.len()),
            },
            "alternative": {
                "label": "Alternative Modes",
                "description": "Direct Contracting, SVP, Negotiated, and other alternative modes.",
                "ngpa_reference": "IRR Sections 31-37",
                "count": alternative,
                "percentage": percentage(alternative, procurements.len()),
            },
            "unknown": {
                "label": "Unclassified",
                "count": unknown,
                "percentage": percentage(unknown, procurements.len()),
            },
            "total": procurements.len(),
        },
        "by_mode": by_mode,
    });

    let procurement_by_id: HashMap<_, _> = procurements
        .iter()
        .map(|procurement| (procurement.id, procurement))
        .collect();
    let recent_activities = stages
        .iter()
        .filter_map(|stage| {
            let procurement = procurement_by_id.get(&stage.procurement_id)?;
            Some(json!({
                "id": procurement.pr_number,
                "title": procurement.title,
                "action": status_label(Some(&stage.status)),
                "date": stage.entered_at.format("%Y-%m-%dT%H:%M:%S%:z"),
                "user": stage.user_name.as_deref().unwrap_or("System"),
                "stage": stage_label(&procurement.procurement_mode, &stage.stage),
            }))
        })
        .take(8)
        .collect();
    let all_priority_actions = if user.role.as_deref() == Some("bac_secretariat") {
        procurements.iter().filter_map(priority_action).collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let pending_actions = all_priority_actions.len();
    let priority_actions = all_priority_actions.into_iter().take(3).collect::<Vec<_>>();

    Ok(DashboardData {
        stats: json!({
            "ongoingProjects": procurements.len() - completed,
            "completedBiddings": completed,
            "totalDocuments": total_documents,
            "pendingActions": pending_actions,
        }),
        recent_procurements,
        procurement_distribution: distribution,
        recent_activities,
        priority_actions,
        phase_statistics: Value::Object(phase_statistics),
        procurements_by_phase: Value::Object(procurements_by_phase),
        mode_statistics,
    })
}

fn stage_label(mode: &str, stage: &str) -> String {
    workflow::stage_definition(mode, stage)
        .and_then(|definition| definition["name"].as_str())
        .map(str::to_owned)
        .unwrap_or_else(|| display_label(stage))
}

fn status_label(status: Option<&str>) -> String {
    status.map(display_label).unwrap_or_else(|| "Not started".to_owned())
}

fn display_label(value: &str) -> String {
    value
        .split(['_', '-'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().to_string() + chars.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn percentage(count: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        ((count as f64 / total as f64) * 1000.0).round() / 10.0
    }
}

fn mode_label(mode: &str) -> &'static str {
    match mode {
        "competitive_bidding" => "Competitive Bidding",
        "limited_source_bidding" => "Limited Source Bidding",
        "competitive_dialogue" => "Competitive Dialogue",
        "unsolicited_offer_with_bid_matching" => "Unsolicited Offer with Bid Matching",
        "direct_contracting" => "Direct Contracting",
        "direct_acquisition" => "Direct Acquisition",
        "repeat_order" => "Repeat Order",
        "small_value_procurement" => "Small Value Procurement",
        "negotiated_procurement" => "Negotiated Procurement",
        "direct_sales" => "Direct Sales",
        "direct_procurement_for_sti" => "Direct Procurement for Science, Technology and Innovation",
        _ => "Unknown",
    }
}

fn mode_type(mode: &str) -> Option<bool> {
    match mode {
        "competitive_bidding"
        | "limited_source_bidding"
        | "competitive_dialogue"
        | "unsolicited_offer_with_bid_matching" => Some(false),
        "direct_contracting"
        | "direct_acquisition"
        | "repeat_order"
        | "small_value_procurement"
        | "negotiated_procurement"
        | "direct_sales"
        | "direct_procurement_for_sti" => Some(true),
        _ => None,
    }
}

fn priority_action(procurement: &Procurement) -> Option<Value> {
    let stage = procurement.current_stage.as_deref()?;
    let status = procurement.current_status.as_deref()?;
    let action = match (stage, status) {
        ("procurement_initiation", "procurement_submitted") => "Continue Procurement Processing",
        ("pre_procurement_conference", "pre_procurement_conference_held") => {
            "Upload Pre-Procurement Conference Documents"
        }
        ("pre_procurement_conference", "pre_procurement_conference_completed")
        | ("bidding_documents", "pre_procurement_conference_completed" | "pre_procurement_conference_skipped") => {
            "Upload Bidding Documents"
        }
        ("pre_bid_conference", "bidding_documents_published") => "Upload Pre-Bid Conference Documents",
        ("supplemental_bid_bulletin", "pre_bid_conference_completed") => "Upload Supplemental Bid Bulletin Documents",
        ("bid_opening", "supplemental_bulletins_completed") => "Upload Bid Opening Documents",
        ("bid_evaluation", "bids_opened") => "Upload Bid Evaluation Documents",
        ("post_qualification", "bids_evaluated") => "Upload Post-Qualification Documents",
        ("bac_resolution", "post_qualification_verified") => "Record BAC Resolution Documents",
        ("notice_of_award", "resolution_recorded") => "Upload Notice of Award Documents",
        ("performance_bond_contract_and_po", "awarded") => "Upload Performance Bond, Contract, and PO Documents",
        ("notice_to_proceed", "performance_bond_contract_and_po_recorded") => "Upload Notice to Proceed Documents",
        ("monitoring", status) if status != "completed" => "Mark Procurement as Complete",
        ("completion", "monitoring_completed") => "Upload Completion Documents",
        _ => return None,
    };
    let pr_number = &procurement.pr_number;
    let route = if stage == "procurement_initiation" {
        format!("/bac-secretariat/procurement-initiation/{pr_number}")
    } else {
        let phase = workflow::stage_definition(&procurement.procurement_mode, stage)
            .and_then(|definition| definition["phase"].as_str())
            .unwrap_or("procurement");
        let phase_path = match phase {
            "pre_procurement" => "pre-procurement",
            "post_procurement" => "post-procurement",
            _ => "procurement",
        };
        format!("/bac-secretariat/{phase_path}/{pr_number}/{stage}")
    };

    Some(json!({ "id": pr_number, "title": procurement.title, "action": action, "route": route }))
}
