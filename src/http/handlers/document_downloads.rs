use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::model::create;
use laravel::prelude::*;
use sha2::{Digest, Sha256};

use crate::models::{DocumentViewLog, Procurement, ProcurementDocument, ProcurementDocumentPolicy, User};
use crate::services::{audit_logs, audit_streams, multichain::MultiChain};

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(file_key): Params<String>,
    multichain: Inject<MultiChain>,
    request: Request,
) -> laravel::Result<Response> {
    let document = ProcurementDocument::query()
        .filter(ProcurementDocument::file_key.eq(&file_key))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let procurement = Procurement::find_or_fail(document.procurement_id).await?;
    user.authorize(ProcurementDocumentPolicy::download, &procurement)
        .await?;
    if document.blockchain_write_status != "done" {
        return Err(laravel::abort(409));
    }

    let data_txid = document.txid.as_deref().ok_or_else(|| laravel::abort(404))?;
    let bytes = multichain.retrieve_file(&document.file_key, data_txid).await?;
    let actual_hash = format!("{:x}", Sha256::digest(&bytes));
    if actual_hash != document.hash {
        tracing::error!(file_key = %document.file_key, "Refusing to serve a document with a failed integrity check");
        return Err(laravel::abort(502));
    }

    let view = create!(DocumentViewLog {
        user_id: user.id,
        file_key: document.file_key.clone(),
        pr_number: procurement.pr_number.clone(),
        procurement_title: Some(procurement.title.clone()),
        document_type: Some(document.document_type.clone()),
        stage: Some(document.stage.clone()),
        ip_address: request.ip().to_string(),
        user_agent: request.header("user-agent").map(str::to_owned),
        view_duration: None,
        metadata: None,
        viewed_at: laravel::now(),
        ..
    })
    .await?;
    audit_streams::document_access(&view).await;
    audit_logs::record(
        "document.downloaded",
        Some("document"),
        Some(&document.id.to_string()),
        None,
        Some(serde_json::json!({
            "file_key": document.file_key,
            "pr_number": procurement.pr_number,
            "document_type": document.document_type,
        })),
    )
    .await;

    let filename = document.filename.replace(['"', '\r', '\n'], "_");
    Ok(Download::new(&filename, bytes)
        .content_type("application/pdf")
        .with_header("content-disposition", format!("inline; filename=\"{filename}\""))
        .with_header("cache-control", "private, no-cache, no-store, must-revalidate")
        .with_header("pragma", "no-cache")
        .with_header("expires", "0")
        .into_response())
}
