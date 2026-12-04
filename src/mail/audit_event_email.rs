use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Security Alert: {actor_name} performed {action}")]
pub struct AuditEventEmail {
    pub name: String,
    pub action: String,
    pub actor_name: String,
    pub subject_type: Option<String>,
    pub subject_id: Option<String>,
    pub details: String,
    pub severity: String,
    pub timestamp: String,
    pub action_url: String,
}
