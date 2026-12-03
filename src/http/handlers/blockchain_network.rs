use crate::config::services::MultiChainConfig;
use crate::models::{BlockchainNetworkPolicy, User};
use crate::services::{blockchain_network, multichain::MultiChain};
use laravel::auth::Authenticated;
use laravel::config::Section;
use laravel::http::Response;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

pub async fn index(
    Authenticated(actor): Authenticated<User>,
    multichain: Inject<MultiChain>,
    config: Section<MultiChainConfig>,
) -> laravel::Result<Page> {
    actor.authorize(BlockchainNetworkPolicy::view, ()).await?;

    Ok(inertia::render(
        "admin/network-visualization",
        blockchain_network::network_data(&multichain, &config).await,
    ))
}

pub async fn data(
    Authenticated(actor): Authenticated<User>,
    multichain: Inject<MultiChain>,
    config: Section<MultiChainConfig>,
) -> laravel::Result<Response> {
    actor.authorize(BlockchainNetworkPolicy::view, ()).await?;

    Ok(Json(blockchain_network::network_data(&multichain, &config).await).into_response())
}
