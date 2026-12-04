use laravel::mail::Mailable;
use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct DigestViolation {
    pub display_name: String,
    pub severity: String,
    pub stream: String,
    pub stream_key: String,
    pub txid: String,
    pub run_id: String,
    pub recovery_status: String,
    pub detected_at: String,
}

#[derive(Clone, Mailable)]
#[mail(subject = "[ProcuChain Security] Daily Integrity Digest - {date}")]
pub struct IntegrityDigestEmail {
    pub recipient_name: String,
    pub date: String,
    pub total: usize,
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
    pub violations: Vec<DigestViolation>,
    pub action_url: String,
}
