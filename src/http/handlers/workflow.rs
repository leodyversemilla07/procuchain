use laravel::inertia::{self, Page, props};

use crate::services::workflow;

pub async fn show() -> laravel::Result<Page> {
    let workflows = workflow::active_workflows().await?;
    Ok(inertia::render("workflow", props! { workflows }))
}
