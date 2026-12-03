use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Account Security Update - Account Unlocked")]
pub struct AccountUnlockedEmail {
    pub name: String,
    pub email: String,
    pub reason: String,
    pub was_auto_unlocked: bool,
    pub unlocked_by: String,
    pub login_url: String,
    pub support_email: String,
}
