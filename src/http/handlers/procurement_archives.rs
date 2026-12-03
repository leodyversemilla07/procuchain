use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{Procurement, ProcurementArchive, ProcurementPolicy, User};
use crate::services::audit_logs;

#[laravel::input]
#[validate(authenticated)]
pub struct ArchiveProcurement {
    #[validate(max_length(500))]
    reason: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
    Valid(input): Valid<ArchiveProcurement>,
) -> laravel::Result<Redirect> {
    let procurement = find_procurement(&pr_number).await?;
    user.authorize(ProcurementPolicy::archive, &procurement).await?;
    if procurement.current_stage.as_deref() != Some("completed") {
        return Err(laravel::abort(409));
    }

    let already_archived = ProcurementArchive::query()
        .filter(ProcurementArchive::procurement_id.eq(procurement.id))
        .filter(ProcurementArchive::action.eq("archive"))
        .first()
        .await?
        .is_some();
    if already_archived {
        return Err(laravel::abort(409));
    }

    let reason = input.reason;
    create!(ProcurementArchive {
        procurement_id: procurement.id,
        action: "archive",
        reason: reason.as_deref(),
        user_address: user.blockchain_address.as_deref(),
        user_id: Some(user.id),
        txid: None::<String>,
        data_hash: None::<String>,
        blockchain_hash: None::<String>,
        is_blockchain_verified: false,
        last_verified_at: None::<laravel::time::Timestamp>,
        has_breach: false,
        archived_at: laravel::now().timestamp(),
        ..
    })
    .await?;
    audit_logs::record(
        "procurement.archived",
        Some("procurement"),
        Some(&procurement.pr_number),
        None,
        Some(serde_json::json!({"reason": reason})),
    )
    .await;

    Ok(Redirect::back().with("status", "Procurement archived successfully."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
) -> laravel::Result<Redirect> {
    let procurement = find_procurement(&pr_number).await?;
    user.authorize(ProcurementPolicy::restore, &procurement).await?;
    ProcurementArchive::query()
        .filter(ProcurementArchive::procurement_id.eq(procurement.id))
        .filter(ProcurementArchive::action.eq("archive"))
        .delete()
        .await?;
    audit_logs::record(
        "procurement.restored",
        Some("procurement"),
        Some(&procurement.pr_number),
        None,
        None,
    )
    .await;

    Ok(Redirect::back().with("status", "Procurement restored successfully."))
}

async fn find_procurement(pr_number: &str) -> laravel::Result<Procurement> {
    Procurement::query()
        .filter(Procurement::pr_number.eq(pr_number))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
}
