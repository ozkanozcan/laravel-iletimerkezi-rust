//! Typed errors for the İleti Merkezi client and the notification channel.

use crate::messages;
use crate::phone::PhoneError;

/// Result type used across the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Everything that can go wrong while sending through İleti Merkezi.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// İleti Merkezi answered with an error status code.
    #[error(transparent)]
    Api(#[from] ApiError),
    /// The channel or client is not configured correctly.
    #[error(transparent)]
    Channel(#[from] ChannelError),
    /// A phone number is not a Turkish mobile number.
    #[error(transparent)]
    Phone(#[from] PhoneError),
    /// The request never produced an answer (connection, timeout, TLS, invalid body).
    #[error("İleti Merkezi request failed: {0}")]
    Http(#[source] reqwest::Error),
    /// The HTTP client could not be built, for example because of an invalid proxy URL.
    #[error("Invalid İleti Merkezi client configuration: {0}")]
    Config(String),
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Http(error.without_url())
    }
}

impl Error {
    /// The İleti Merkezi status code when this is an [`ApiError`].
    #[must_use]
    pub fn status_code(&self) -> Option<&str> {
        match self {
            Self::Api(error) => Some(error.code()),
            _ => None,
        }
    }
}

/// An error status code answered by İleti Merkezi.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("İleti Merkezi API Error [{code}]: {}", self.message())]
pub struct ApiError {
    code: String,
    description: Option<String>,
    http_status: Option<u16>,
}

impl ApiError {
    /// Create an error from a status code and the message İleti Merkezi sent with it.
    #[must_use]
    pub fn new(code: impl Into<String>, description: Option<String>) -> Self {
        Self {
            code: code.into(),
            description: description.filter(|text| !text.is_empty()),
            http_status: None,
        }
    }

    /// Attach the HTTP status of the response.
    #[must_use]
    pub fn with_http_status(mut self, status: u16) -> Self {
        self.http_status = Some(status);
        self
    }

    /// The status code, for example `"401"`.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// The HTTP status of the response, when known.
    #[must_use]
    pub fn http_status(&self) -> Option<u16> {
        self.http_status
    }

    /// The message İleti Merkezi sent (Turkish), when it sent one.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// A readable English message: the documented text for the code, else the server's message.
    #[must_use]
    pub fn message(&self) -> &str {
        messages::describe(&self.code)
            .map(|known| known.en)
            .or(self.description.as_deref())
            .unwrap_or(messages::UNKNOWN_API_ERROR)
    }

    /// A readable Turkish message: the documented text for the code, else the server's message.
    #[must_use]
    pub fn message_tr(&self) -> &str {
        messages::describe(&self.code)
            .map(|known| known.tr)
            .or(self.description.as_deref())
            .unwrap_or(messages::tr::UNKNOWN_API_ERROR)
    }

    /// Code `401`: wrong key or hash, or an unauthorized IP.
    #[must_use]
    pub fn is_auth_error(&self) -> bool {
        self.code == "401"
    }

    /// Code `402`: not enough balance.
    #[must_use]
    pub fn is_insufficient_balance(&self) -> bool {
        self.code == "402"
    }

    /// Code `450`: the sender is not approved for the account.
    #[must_use]
    pub fn is_invalid_sender(&self) -> bool {
        self.code == "450"
    }

    /// Code `451`: the same text went to the same recipients within ten minutes.
    #[must_use]
    pub fn is_duplicate(&self) -> bool {
        self.code == "451"
    }
}

/// A configuration or routing error raised before İleti Merkezi is called.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ChannelError {
    /// The notifiable type cannot receive İleti Merkezi notifications.
    #[error("Notifiable [{0}] does not implement Receives<Iletimerkezi>.")]
    InvalidNotifiable(String),
    /// `ILETIMERKEZI_KEY` or `ILETIMERKEZI_HASH` is empty.
    #[error("{}", messages::MISSING_CREDENTIALS)]
    MissingCredentials,
    /// No sender on the message or in the configuration.
    #[error("{}", messages::MISSING_SENDER)]
    MissingSender,
    /// No recipient on the message or from the notifiable.
    #[error("{}", messages::MISSING_RECIPIENT)]
    MissingRecipient,
    /// The message has no text.
    #[error("{}", messages::EMPTY_MESSAGE)]
    EmptyMessage,
    /// A bulk send was given no messages.
    #[error("{}", messages::NO_MESSAGES)]
    NothingToSend,
}

impl ChannelError {
    /// The Turkish version of this error's message.
    #[must_use]
    pub fn message_tr(&self) -> String {
        match self {
            Self::InvalidNotifiable(name) => format!("Alıcı [{name}] Receives<Iletimerkezi> uygulamıyor."),
            Self::MissingCredentials => messages::tr::MISSING_CREDENTIALS.to_owned(),
            Self::MissingSender => messages::tr::MISSING_SENDER.to_owned(),
            Self::MissingRecipient => messages::tr::MISSING_RECIPIENT.to_owned(),
            Self::EmptyMessage => messages::tr::EMPTY_MESSAGE.to_owned(),
            Self::NothingToSend => messages::tr::NO_MESSAGES.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documented_codes_have_english_and_turkish_messages() {
        let error = ApiError::new("450", Some("raw".into()));

        assert!(error.message().contains("sender is not approved"));
        assert_eq!(error.message_tr(), "Gönderilen başlık kullanıma uygun değil");
        assert!(error.is_invalid_sender());
        assert_eq!(
            error.to_string(),
            format!("İleti Merkezi API Error [450]: {}", error.message())
        );
    }

    #[test]
    fn unknown_codes_fall_back_to_the_server_message() {
        assert_eq!(ApiError::new("999", Some("odd".into())).message(), "odd");
        assert_eq!(ApiError::new("999", None).message(), messages::UNKNOWN_API_ERROR);
    }

    #[test]
    fn predicates_follow_the_documented_codes() {
        assert!(ApiError::new("401", None).is_auth_error());
        assert!(ApiError::new("402", None).is_insufficient_balance());
        assert!(ApiError::new("451", None).is_duplicate());
        assert!(!ApiError::new("200", None).is_auth_error());
    }
}
