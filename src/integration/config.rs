use std::fmt;

use ::laravel::config::Section;
use ::laravel::time::ExactDuration;

use crate::client::ClientConfig;
use crate::message::IysList;

/// The `iletimerkezi` configuration section, read from the environment (`config/iletimerkezi.php`).
///
/// Override single fields in `src/app.rs` with `config.section_mut::<IletimerkeziConfig>().logging = true`.
#[derive(Clone, Section)]
pub struct IletimerkeziConfig {
    /// API key.
    #[env("ILETIMERKEZI_KEY")]
    pub key: String,
    /// API hash.
    #[env("ILETIMERKEZI_HASH")]
    pub hash: String,
    /// Default approved sender (at most 11 characters, no Turkish characters).
    #[env("ILETIMERKEZI_SENDER")]
    pub sender: Option<String>,
    /// Check messages against İYS by default. Commercial messages must be checked.
    #[env("ILETIMERKEZI_IYS", default = true)]
    pub iys: bool,
    /// İYS list: `BIREYSEL` (default) or `TACIR`.
    #[env("ILETIMERKEZI_IYS_LIST", default = IysList::Individual)]
    pub iys_list: IysList,
    /// API base URL, for proxies and tests.
    #[env("ILETIMERKEZI_API_URL", default = "https://api.iletimerkezi.com")]
    pub api_url: String,
    /// Request timeout.
    #[env("ILETIMERKEZI_TIMEOUT", seconds, default = 30)]
    pub timeout: ExactDuration,
    /// Connect timeout.
    #[env("ILETIMERKEZI_CONNECT_TIMEOUT", seconds, default = 10)]
    pub connect_timeout: ExactDuration,
    /// Optional proxy URL.
    #[env("ILETIMERKEZI_PROXY")]
    pub proxy: Option<String>,
    /// Emit a debug log line for every send (message texts are never logged).
    #[env("ILETIMERKEZI_LOGGING", default = false)]
    pub logging: bool,
}

impl fmt::Debug for IletimerkeziConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let redacted = |secret: &str| if secret.is_empty() { "<unset>" } else { "<redacted>" };

        f.debug_struct("IletimerkeziConfig")
            .field("key", &redacted(&self.key))
            .field("hash", &redacted(&self.hash))
            .field("sender", &self.sender)
            .field("iys", &self.iys)
            .field("api_url", &self.api_url)
            .finish_non_exhaustive()
    }
}

impl IletimerkeziConfig {
    /// The framework-independent client settings for this section.
    #[must_use]
    pub fn client_config(&self) -> ClientConfig {
        let non_empty = |value: &Option<String>| value.clone().filter(|value| !value.is_empty());

        ClientConfig {
            key: self.key.clone(),
            hash: self.hash.clone(),
            sender: non_empty(&self.sender),
            iys: self.iys,
            iys_list: self.iys_list,
            api_url: self.api_url.clone(),
            timeout: self.timeout.into(),
            connect_timeout: self.connect_timeout.into(),
            proxy: non_empty(&self.proxy),
            logging: self.logging,
        }
    }
}
