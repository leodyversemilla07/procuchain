use laravel::mail::Mailable;
use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct EmailFieldDifference {
    pub field: String,
    pub old_value: String,
    pub new_value: String,
}

#[derive(Clone, Mailable)]
#[mail(subject = "[ProcuChain Security] {display_name} — {stream_key}")]
pub struct IntegrityBreachEmail {
    pub recipient_name: String,
    pub display_name: String,
    pub severity: String,
    pub severity_label: String,
    pub stream: String,
    pub stream_key: String,
    pub txid: String,
    pub run_id: String,
    pub detected_at: String,
    pub field_differences: Vec<EmailFieldDifference>,
    pub action_url: String,
    pub repair_command: String,
}
