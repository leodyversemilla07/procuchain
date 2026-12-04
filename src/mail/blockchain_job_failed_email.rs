use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Action Required: {operation_label} Failed - {pr_number}")]
pub struct BlockchainJobFailedEmail {
    pub name: String,
    pub operation: String,
    pub operation_label: String,
    pub pr_number: String,
    pub job_id: String,
    pub error_message: String,
    pub action_url: String,
}
