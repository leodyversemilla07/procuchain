use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Procurement Correction Submitted: {pr_number} - {procurement_title}")]
pub struct ProcurementCorrectionSubmittedEmail {
    pub name: String,
    pub pr_number: String,
    pub procurement_title: String,
    pub corrected_by: String,
    pub reason: String,
    pub changed_fields: Vec<String>,
    pub timestamp: String,
    pub correction_txid: Option<String>,
    pub action_url: String,
}
