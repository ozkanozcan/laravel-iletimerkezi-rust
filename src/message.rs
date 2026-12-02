//! The message builder (`IletimerkeziMessage`) and the small value types it uses.

use std::fmt;
use std::str::FromStr;

use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};

/// Which İYS list a commercial message is checked against (`iysList`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IysList {
    /// `BIREYSEL`: individual recipients.
    #[default]
    Individual,
    /// `TACIR`: tradesperson recipients.
    Tradesperson,
}

impl IysList {
    /// The value sent to İleti Merkezi.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Individual => "BIREYSEL",
            Self::Tradesperson => "TACIR",
        }
    }
}

impl fmt::Display for IysList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The value of `ILETIMERKEZI_IYS_LIST` was not `BIREYSEL` or `TACIR`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Unknown IYS list [{0}]. Use BIREYSEL or TACIR.")]
pub struct UnknownIysList(pub String);

impl FromStr for IysList {
    type Err = UnknownIysList;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "bireysel" | "individual" => Ok(Self::Individual),
            "tacir" | "tradesperson" => Ok(Self::Tradesperson),
            _ => Err(UnknownIysList(value.to_owned())),
        }
    }
}

/// Options shared by every message of one send request (one İleti Merkezi "order").
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendOptions {
    /// Sender (`sender`), overriding `ILETIMERKEZI_SENDER`.
    pub sender: Option<String>,
    /// Scheduled send time (`sendDateTime`), Turkey local time, to the minute.
    pub send_at: Option<DateTime>,
    /// Check against İYS (`iys`), overriding `ILETIMERKEZI_IYS`.
    pub iys: Option<bool>,
    /// İYS list (`iysList`), overriding `ILETIMERKEZI_IYS_LIST`.
    pub iys_list: Option<IysList>,
}

impl SendOptions {
    /// Empty options: everything comes from the configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Override the sender.
    #[must_use]
    pub fn sender(mut self, sender: impl Into<String>) -> Self {
        self.sender = Some(sender.into());
        self
    }

    /// Send at a later time (Turkey local time).
    #[must_use]
    pub fn send_at(mut self, at: DateTime) -> Self {
        self.send_at = Some(at);
        self
    }

    /// Turn the İYS check on or off for this send.
    #[must_use]
    pub fn iys(mut self, check: bool) -> Self {
        self.iys = Some(check);
        self
    }

    /// Choose the İYS list for this send.
    #[must_use]
    pub fn iys_list(mut self, list: IysList) -> Self {
        self.iys_list = Some(list);
        self
    }
}

/// One SMS: text plus optional recipient and [`SendOptions`].
///
/// ```
/// use laravel_iletimerkezi::IletimerkeziMessage;
///
/// let message = IletimerkeziMessage::create("Siparişiniz yola çıktı").sender("MYBRAND");
/// assert_eq!(message.get_text(), Some("Siparişiniz yola çıktı"));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IletimerkeziMessage {
    text: Option<String>,
    to: Option<String>,
    options: SendOptions,
}

impl IletimerkeziMessage {
    /// An empty message (text unset).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A message with the given text.
    #[must_use]
    pub fn create(text: impl Into<String>) -> Self {
        Self::new().text(text)
    }

    /// Set the text.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Send to this number instead of the notifiable's route.
    #[must_use]
    pub fn to(mut self, number: impl Into<String>) -> Self {
        self.to = Some(number.into());
        self
    }

    /// Override the sender.
    #[must_use]
    pub fn sender(mut self, sender: impl Into<String>) -> Self {
        self.options.sender = Some(sender.into());
        self
    }

    /// Schedule the message (Turkey local time).
    #[must_use]
    pub fn send_at(mut self, at: DateTime) -> Self {
        self.options.send_at = Some(at);
        self
    }

    /// Turn the İYS check on or off for this message.
    #[must_use]
    pub fn iys(mut self, check: bool) -> Self {
        self.options.iys = Some(check);
        self
    }

    /// Choose the İYS list for this message.
    #[must_use]
    pub fn iys_list(mut self, list: IysList) -> Self {
        self.options.iys_list = Some(list);
        self
    }

    /// The text, when set.
    #[must_use]
    pub fn get_text(&self) -> Option<&str> {
        self.text.as_deref()
    }

    /// The recipient override, when set.
    #[must_use]
    pub fn get_to(&self) -> Option<&str> {
        self.to.as_deref()
    }

    /// The send options.
    #[must_use]
    pub fn options(&self) -> &SendOptions {
        &self.options
    }
}

impl From<&str> for IletimerkeziMessage {
    fn from(text: &str) -> Self {
        Self::create(text)
    }
}

impl From<String> for IletimerkeziMessage {
    fn from(text: String) -> Self {
        Self::create(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iys_lists_parse_like_the_env_variable() {
        assert_eq!("BIREYSEL".parse(), Ok(IysList::Individual));
        assert_eq!("tacir".parse(), Ok(IysList::Tradesperson));
        assert!("other".parse::<IysList>().is_err());
        assert_eq!(IysList::Tradesperson.to_string(), "TACIR");
    }

    #[test]
    fn the_builder_sets_everything() {
        let at = jiff::civil::date(2026, 12, 24).at(9, 30, 0, 0);
        let message = IletimerkeziMessage::create("hi")
            .to("0532 123 45 67")
            .sender("BRAND")
            .iys(false)
            .iys_list(IysList::Tradesperson)
            .send_at(at);

        assert_eq!(message.get_to(), Some("0532 123 45 67"));
        assert_eq!(message.options().sender.as_deref(), Some("BRAND"));
        assert_eq!(message.options().send_at, Some(at));
        assert_eq!(message.options().iys, Some(false));
    }
}
