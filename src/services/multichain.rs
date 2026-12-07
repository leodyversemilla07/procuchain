use laravel::config::Section;
use laravel::container::singleton;
use laravel::http::client;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::services::MultiChainConfig;
use crate::services::streams;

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
    pub fn at_node(&self, host: &str, port: u16) -> Self {
        Self {
            host: host.to_owned(),
            port,
            username: self.username.clone(),
            password: self.password.clone(),
            chain_name: self.chain_name.clone(),
            use_ssl: self.use_ssl,
            timeout: self.timeout,
        }
    }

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

    pub async fn get_stream_item(&self, stream: &str, txid: &str) -> laravel::Result<serde_json::Value> {
        self.call("getstreamitem", json!([stream, txid, true])).await
    }

    pub async fn list_stream_key_items(
        &self,
        stream: &str,
        key: &str,
        count: usize,
    ) -> laravel::Result<Vec<serde_json::Value>> {
        self.list_stream_key_items_from(stream, key, false, count, 0, true)
            .await
    }

    pub async fn subscribe(&self, stream: &str) -> laravel::Result<()> {
        self.call("subscribe", json!([stream, true])).await?;
        Ok(())
    }

    /// Whether a stream exists on the node.
    pub async fn stream_exists(&self, stream: &str) -> bool {
        self.call("getstreaminfo", json!([stream])).await.is_ok()
    }

    /// Create a stream on the node.
    pub async fn create_stream(&self, stream: &str, description: &str, purpose: &str) -> laravel::Result<()> {
        self.call(
            "create",
            json!(["stream", stream, true, { "description": description, "purpose": purpose }]),
        )
        .await?;
        Ok(())
    }

    /// Grant a permission to an address, globally or on a single stream.
    pub async fn grant(&self, address: &str, permission: &str) -> laravel::Result<()> {
        self.call("grant", json!([address, permission])).await?;
        Ok(())
    }

    /// The filters deployed on the node for stream items.
    pub async fn list_stream_filters(&self) -> laravel::Result<Vec<Value>> {
        serde_json::from_value(self.call("liststreamfilters", json!([])).await?).map_err(|_| laravel::abort(502))
    }

    /// The filters deployed on the node for transactions.
    pub async fn list_tx_filters(&self) -> laravel::Result<Vec<Value>> {
        serde_json::from_value(self.call("listtxfilters", json!([])).await?).map_err(|_| laravel::abort(502))
    }

    /// Deploy a smart filter, either for stream items or for transactions.
    pub async fn create_filter(&self, kind: &str, name: &str, code: &str) -> laravel::Result<()> {
        self.call("create", json!([kind, name, false, code])).await?;
        Ok(())
    }

    /// Approve or withdraw a smart filter.
    pub async fn approve_filter(
        &self,
        address: &str,
        filter: &str,
        approve: bool,
        stream: Option<&str>,
    ) -> laravel::Result<()> {
        let params = match stream {
            Some(stream) => json!({ "for": stream, "approve": approve }),
            None => json!(approve),
        };

        self.call("approvefrom", json!([address, filter, params])).await?;
        Ok(())
    }

    /// The addresses the node knows about.
    pub async fn get_addresses(&self) -> laravel::Result<Vec<Value>> {
        serde_json::from_value(self.call("getaddresses", json!([])).await?).map_err(|_| laravel::abort(502))
    }

    pub async fn list_stream_key_items_from(
        &self,
        stream: &str,
        key: &str,
        verbose: bool,
        count: usize,
        start: i64,
        local_ordering: bool,
    ) -> laravel::Result<Vec<serde_json::Value>> {
        let items = self
            .call(
                "liststreamkeyitems",
                json!([stream, key, verbose, count, start, local_ordering]),
            )
            .await?;
        serde_json::from_value(items).map_err(|_| laravel::abort(502))
    }

    pub async fn get_tx_out_data(&self, txid: &str, vout: u32) -> laravel::Result<String> {
        self.call("gettxoutdata", json!([txid, vout]))
            .await?
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| laravel::abort(502))
    }

    pub async fn retrieve_file(&self, file_key: &str, data_txid: &str) -> laravel::Result<Vec<u8>> {
        let data_key = file_key.replace('/', "_");
        let metadata_items = self.list_stream_key_items(streams::FILE_METADATA, &data_key, 1).await?;
        let metadata = metadata_items.first().map(|item| &item["data"]["json"]);
        if metadata.and_then(|value| value["storage_method"].as_str()) == Some("on_chain_chunked") {
            let chunk_txids = metadata
                .and_then(|value| value["chunk_txids"].as_array())
                .ok_or_else(|| laravel::abort(502))?;
            let mut bytes = Vec::new();
            for chunk in chunk_txids {
                let txid = chunk["txid"].as_str().ok_or_else(|| laravel::abort(502))?;
                let item = self.get_stream_item(streams::FILE_CHUNKS, txid).await?;
                bytes.extend(self.decode_item_data(&item).await?);
            }
            return Ok(bytes);
        }

        let item = self.get_stream_item(streams::FILE_DATA, data_txid).await?;
        self.decode_item_data(&item).await
    }

    pub async fn new_address(&self) -> laravel::Result<String> {
        self.call("getnewaddress", json!([]))
            .await?
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| laravel::abort(502))
    }

    pub async fn validate_address(&self, address: &str) -> laravel::Result<bool> {
        Ok(self.call("validateaddress", json!([address])).await?["isvalid"] == true)
    }

    pub async fn get_info(&self) -> laravel::Result<serde_json::Value> {
        self.call("getinfo", json!([])).await
    }

    pub async fn get_blockchain_info(&self) -> laravel::Result<Value> {
        self.call("getblockchaininfo", json!([])).await
    }

    pub async fn get_network_info(&self) -> laravel::Result<Value> {
        self.call("getnetworkinfo", json!([])).await
    }

    pub async fn get_peer_info(&self) -> laravel::Result<Vec<Value>> {
        serde_json::from_value(self.call("getpeerinfo", json!([])).await?).map_err(|_| laravel::abort(502))
    }

    pub async fn get_block(&self, block: Value, verbosity: u8) -> laravel::Result<Value> {
        self.call("getblock", json!([block, verbosity])).await
    }

    pub async fn get_raw_transaction(&self, txid: &str, verbose: bool) -> laravel::Result<Value> {
        self.call("getrawtransaction", json!([txid, verbose])).await
    }

    pub async fn list_streams(&self) -> laravel::Result<Vec<Value>> {
        serde_json::from_value(self.call("liststreams", json!(["*", true, 1000, 0])).await?)
            .map_err(|_| laravel::abort(502))
    }

    pub async fn list_stream_items(
        &self,
        stream: &str,
        verbose: bool,
        count: u64,
        start: i64,
    ) -> laravel::Result<Vec<Value>> {
        serde_json::from_value(
            self.call("liststreamitems", json!([stream, verbose, count, start]))
                .await?,
        )
        .map_err(|_| laravel::abort(502))
    }

    pub async fn list_addresses(&self) -> laravel::Result<Vec<Value>> {
        serde_json::from_value(self.call("listaddresses", json!([])).await?).map_err(|_| laravel::abort(502))
    }

    pub async fn list_address(&self, address: &str) -> laravel::Result<Vec<Value>> {
        serde_json::from_value(self.call("listaddresses", json!([address, true])).await?)
            .map_err(|_| laravel::abort(502))
    }

    pub async fn validate_address_details(&self, address: &str) -> laravel::Result<Value> {
        self.call("validateaddress", json!([address])).await
    }

    async fn decode_item_data(&self, item: &Value) -> laravel::Result<Vec<u8>> {
        let data = &item["data"];
        let hex_data = if let Some(value) = data.as_str() {
            value.to_owned()
        } else if let Some(value) = data["hex"].as_str() {
            value.to_owned()
        } else if let Some(txid) = data["txid"].as_str().or_else(|| item["txid"].as_str()) {
            let vout = data["vout"].as_u64().or_else(|| item["vout"].as_u64()).unwrap_or(0) as u32;
            self.get_tx_out_data(txid, vout).await?
        } else {
            return Err(laravel::abort(502));
        };
        decode_hex(&hex_data).ok_or_else(|| laravel::abort(502))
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

        Ok(rpc.result.unwrap_or(serde_json::Value::Null))
    }
}

fn decode_hex(value: &str) -> Option<Vec<u8>> {
    if !value.len().is_multiple_of(2) {
        return None;
    }
    value
        .as_bytes()
        .chunks(2)
        .map(|pair| {
            let pair = std::str::from_utf8(pair).ok()?;
            u8::from_str_radix(pair, 16).ok()
        })
        .collect()
}
