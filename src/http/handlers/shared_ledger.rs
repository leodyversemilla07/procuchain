use laravel::auth::Authenticated;
use laravel::config::Section;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::config::services::MultiChainConfig;
use crate::models::{SharedLedgerPolicy, User};
use crate::services::{multichain::MultiChain, shared_ledger};

pub async fn admin(
    Authenticated(user): Authenticated<User>,
    multichain: Inject<MultiChain>,
    config: Section<MultiChainConfig>,
    Query(filters): Query<shared_ledger::LedgerFilters>,
) -> laravel::Result<Page> {
    render_for_role(&user, "admin", &multichain, &config, filters, "admin").await
}

pub async fn bac_secretariat(
    Authenticated(user): Authenticated<User>,
    multichain: Inject<MultiChain>,
    config: Section<MultiChainConfig>,
    Query(filters): Query<shared_ledger::LedgerFilters>,
) -> laravel::Result<Page> {
    render_for_role(
        &user,
        "bac_secretariat",
        &multichain,
        &config,
        filters,
        "bac-secretariat",
    )
    .await
}

pub async fn bac_chairman(
    Authenticated(user): Authenticated<User>,
    multichain: Inject<MultiChain>,
    config: Section<MultiChainConfig>,
    Query(filters): Query<shared_ledger::LedgerFilters>,
) -> laravel::Result<Page> {
    render_for_role(&user, "bac_chairman", &multichain, &config, filters, "bac-chairman").await
}

pub async fn hope(
    Authenticated(user): Authenticated<User>,
    multichain: Inject<MultiChain>,
    config: Section<MultiChainConfig>,
    Query(filters): Query<shared_ledger::LedgerFilters>,
) -> laravel::Result<Page> {
    render_for_role(&user, "hope", &multichain, &config, filters, "hope").await
}

async fn render_for_role(
    user: &User,
    role: &str,
    multichain: &MultiChain,
    config: &MultiChainConfig,
    filters: shared_ledger::LedgerFilters,
    node: &str,
) -> laravel::Result<Page> {
    if user.role.as_deref() != Some(role) {
        return Err(laravel::abort(403));
    }
    user.authorize(SharedLedgerPolicy::view, ()).await?;

    Ok(inertia::render(
        "shared-ledger",
        shared_ledger::page(multichain, config, filters, node).await,
    ))
}
