use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Procurement Update: {stage_identifier} - {procurement_title}")]
pub struct ProcurementStageUpdatedEmail {
    pub name: String,
    pub pr_number: String,
    pub procurement_title: String,
    pub stage_identifier: String,
    pub current_status: String,
    pub timestamp: String,
    pub action_type: String,
    pub document_count: i32,
    pub next_stage: Option<String>,
    pub action_url: String,
}
