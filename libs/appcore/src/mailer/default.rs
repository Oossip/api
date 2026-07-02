use std::fmt;

use lettre::{
    Message, SmtpTransport, Transport,
    message::{Mailbox, MultiPart, SinglePart},
};

use crate::{
    common::{AppResult, error::app::AppError},
    config::Config,
};

#[derive(Clone)]
pub struct Mailer {
    mailer: SmtpTransport,
    from_email: Mailbox,
}

impl fmt::Debug for Mailer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Mailer")
            .field("default", &"<redacted>")
            .finish()
    }
}

impl Mailer {
    pub async fn new(config: &Config) -> Self {
        Self {
            mailer: SmtpTransport::from_url(&config.mailer_host)
                .unwrap()
                .build(),
            from_email: format!("Ossip <{}>", config.mailer_default_from)
                .parse::<Mailbox>()
                .unwrap(),
        }
    }
}

impl Mailer {
    pub async fn send_register_verification(&self, email: &str, url: &str) -> AppResult<()> {
        self.send(
            email,
            "Confirm Account",
            &format!(
                include_str!("templates/auth_register.html"),
                // TODO: complete with valid data
                token = url
            ),
        )
        .await
    }

    pub async fn send_recover_password_verification(
        &self,
        email: &str,
        url: &str,
    ) -> AppResult<()> {
        self.send(
            email,
            "Recover Password",
            &format!(
                include_str!("templates/auth_recover_password.html"),
                // TODO: complete with valid data
                token = url
            ),
        )
        .await
    }

    pub async fn send_recover_password_done(&self, email: &str) -> AppResult<()> {
        self.send(
            email,
            "Password Changed",
            &format!(include_str!("templates/auth_recover_password_ok.html")),
        )
        .await
    }

    pub async fn send(&self, to: &str, subject: &str, html_content: &str) -> AppResult<()> {
        let to_email = to.parse::<Mailbox>().unwrap();

        // Define the email with HTML part
        let email = Message::builder()
            .from(self.from_email.clone())
            .to(to_email)
            .subject(subject)
            .multipart(
                MultiPart::alternative().singlepart(SinglePart::html(html_content.to_string())),
            )
            .unwrap();

        self.mailer
            .send(&email)
            .map_err(|e| AppError::MailError(e))
            .map(|_op| ())
    }
}
