use laravel::config::Section;
use laravel::container::singleton;
use laravel::http::client;
use serde::Deserialize;
use serde_json::json;

use crate::config::services::MultiChainConfig;

#[derive(Deserialize)]
struct RpcResponse {
    result: Option<serde_json::Value>,
    error: Option<serde_json::Value>,
}

pub struct MultiChain {
    host: String,
    port: u16,
    username: String,
    password: Option<String>,
    chain_name: String,
    use_ssl: bool,
    timeout: laravel::time::ExactDuration,
}

#[singleton]
async fn multichain(config: Section<MultiChainConfig>) -> laravel::Result<MultiChain> {
    Ok(MultiChain {
        host: config.host.clone(),
        port: config.port,
        username: config.username.clone(),
        password: config.password.clone(),
        chain_name: config.chain_name.clone(),
        use_ssl: config.use_ssl,
        timeout: config.timeout,
    })
}

impl MultiChain {
    pub async fn publish(&self, stream: &str, key: &str, data: serde_json::Value) -> laravel::Result<String> {
        self.call("publish", json!([stream, key, data]))
            .await?
            .as_str()
            .map(str::to_owned)
            .filter(|txid| !txid.is_empty())
            .ok_or_else(|| laravel::abort(502))
    }

    pub async fn publish_multi(&self, stream: &str, items: serde_json::Value) -> laravel::Result<String> {
        self.call("publishmulti", json!([stream, items]))
            .await?
            .as_str()
            .map(str::to_owned)
            .filter(|txid| !txid.is_empty())
            .ok_or_else(|| laravel::abort(502))
    }

    pub async fn new_address(&self) -> laravel::Result<String> {
        self.call("getnewaddress", json!([]))
            .await?
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| laravel::abort(502))
    }

    pub async fn get_info(&self) -> laravel::Result<serde_json::Value> {
        self.call("getinfo", json!([])).await
    }

    async fn call(&self, method: &str, params: serde_json::Value) -> laravel::Result<serde_json::Value> {
        let Some(password) = self.password.as_deref() else {
            tracing::error!("MultiChain RPC password is not configured");
            return Err(laravel::abort(503));
        };

        let scheme = if self.use_ssl { "https" } else { "http" };
        let url = format!("{scheme}://{}:{}/", self.host, self.port);
        let response = match client::post(url)
            .basic_auth(&self.username, password)
            .json(json!({
                "id": 1,
                "method": method,
                "params": params,
                "chain_name": self.chain_name,
            }))
            .timeout(self.timeout)
            .await
        {
            Ok(response) => response,
            Err(error) => {
                tracing::error!(%error, "MultiChain getnewaddress connection failed");
                return Err(laravel::abort(502));
            }
        };

        if !response.successful() {
            tracing::error!(status = %response.status(), "MultiChain RPC request failed");
            return Err(laravel::abort(502));
        }

        let rpc: RpcResponse = match response.json() {
            Ok(rpc) => rpc,
            Err(_) => {
                tracing::error!("MultiChain returned an invalid RPC response");
                return Err(laravel::abort(502));
            }
        };

        if rpc.error.is_some() {
            tracing::error!(method, "MultiChain rejected RPC request");
            return Err(laravel::abort(502));
        }

        rpc.result.ok_or_else(|| laravel::abort(502))
    }
}
