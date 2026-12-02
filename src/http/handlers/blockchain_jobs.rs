use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Procurement, ProcurementPolicy, User};

pub async fn status(
    Authenticated(user): Authenticated<User>,
    Params(job_id): Params<String>,
) -> laravel::Result<Json<serde_json::Value>> {
    let procurement = Procurement::query()
        .filter(Procurement::job_id.eq(&job_id))
        .first_or_fail()
        .await?;
    user.authorize(ProcurementPolicy::view, &procurement).await?;

    let payload = match procurement.blockchain_write_status.as_str() {
        "done" => json!({
            "status": "done",
            "result": {
                "pr_number": procurement.pr_number,
                "metadata_txid": procurement.metadata_txid,
                "status_txid": procurement.status_txid,
            }
        }),
        "failed" => json!({ "status": "failed", "error": procurement.blockchain_write_error }),
        _ => json!({ "status": "pending" }),
    };
    Ok(Json(payload))
}
