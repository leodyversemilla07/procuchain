use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Account Security Alert - Account Locked")]
pub struct AccountLockedEmail {
    pub name: String,
    pub email: String,
    pub reason: String,
    pub duration: String,
    pub unlock_time: Option<String>,
    pub support_email: String,
}
