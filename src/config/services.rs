use laravel::config::Section;
use laravel::time::ExactDuration;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct WebPushConfig {
    #[env("VAPID_PUBLIC_KEY")]
    pub public_key: Option<String>,
    /// The VAPID private key, either a PEM document or a base64url encoded key.
    #[env("VAPID_PRIVATE_KEY")]
    pub private_key: Option<String>,
    /// The contact the push service uses to reach the application owner.
    #[env("VAPID_SUBJECT")]
    pub subject: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct IntegrityConfig {
    #[env("INTEGRITY_BREACH_EMAIL_ENABLED", default = true)]
    pub breach_email_enabled: bool,
    #[env("INTEGRITY_BREACH_DIGEST_ENABLED", default = true)]
    pub breach_digest_enabled: bool,
    #[env("INTEGRITY_BREACH_DIGEST_TIME", default = "08:00")]
    pub breach_digest_time: String,
    #[env("INTEGRITY_BREACH_COOLDOWN_HOURS", default = 24)]
    pub breach_cooldown_hours: i64,
    #[env("INTEGRITY_BREACH_MIN_SEVERITY", default = "high")]
    pub breach_min_severity: String,
}

#[derive(Debug, Clone, Section)]
pub struct MultiChainConfig {
    #[env("MULTICHAIN_RPC_HOST", default = "127.0.0.1")]
    pub host: String,
    #[env("MULTICHAIN_RPC_PORT", default = 4786)]
    pub port: u16,
    #[env("MULTICHAIN_RPC_USERNAME", default = "multichainrpc")]
    pub username: String,
    #[env("MULTICHAIN_RPC_PASSWORD")]
    pub password: Option<String>,
    #[env("MULTICHAIN_CHAIN_NAME", default = "procuchain")]
    pub chain_name: String,
    #[env("MULTICHAIN_USE_SSL", default = false)]
    pub use_ssl: bool,
    #[env("MULTICHAIN_TIMEOUT", seconds, default = 15)]
    pub timeout: ExactDuration,
    #[env("MULTICHAIN_NETWORK_NODES_JSON")]
    pub network_nodes_json: Option<String>,
    #[env("MULTICHAIN_AUDIT_STREAMS_ENABLED", default = true)]
    pub audit_streams_enabled: bool,
}
