use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "New Login Location Detected")]
pub struct NewLocationLoginAlertEmail {
    pub name: String,
    pub location: String,
    pub ip_address: String,
    pub user_agent: Option<String>,
    pub login_time: String,
}
