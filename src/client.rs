//! The İleti Merkezi JSON API client (`IletimerkeziClient`).

use std::fmt;
use std::sync::Once;
use std::time::Duration;

use jiff::civil::DateTime;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::error::{ApiError, ChannelError, Error, Result};
use crate::message::{IletimerkeziMessage, IysList, SendOptions};
use crate::phone::PhoneNumber;

/// The public İleti Merkezi API base URL.
pub const DEFAULT_API_URL: &str = "https://api.iletimerkezi.com";

/// Settings of an [`IletimerkeziClient`]; the equivalent of `config/iletimerkezi.php`.
#[derive(Clone)]
pub struct ClientConfig {
    /// API key (`ILETIMERKEZI_KEY`).
    pub key: String,
    /// API hash (`ILETIMERKEZI_HASH`).
    pub hash: String,
    /// Default approved sender, at most 11 characters, no Turkish characters (`ILETIMERKEZI_SENDER`).
    pub sender: Option<String>,
    /// Check messages against İYS by default (`ILETIMERKEZI_IYS`). Commercial messages must be checked.
    pub iys: bool,
    /// Default İYS list (`ILETIMERKEZI_IYS_LIST`).
    pub iys_list: IysList,
    /// API base URL, overridable for proxies and tests (`ILETIMERKEZI_API_URL`).
    pub api_url: String,
    /// Total request timeout (`ILETIMERKEZI_TIMEOUT`).
    pub timeout: Duration,
    /// Connect timeout (`ILETIMERKEZI_CONNECT_TIMEOUT`).
    pub connect_timeout: Duration,
    /// Optional proxy URL (`ILETIMERKEZI_PROXY`).
    pub proxy: Option<String>,
    /// Emit a `tracing` debug event for every send (`ILETIMERKEZI_LOGGING`). Message texts are never logged.
    pub logging: bool,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            key: String::new(),
            hash: String::new(),
            sender: None,
            iys: true,
            iys_list: IysList::Individual,
            api_url: DEFAULT_API_URL.to_owned(),
            timeout: Duration::from_secs(30),
            connect_timeout: Duration::from_secs(10),
            proxy: None,
            logging: false,
        }
    }
}

impl ClientConfig {
    /// Settings with credentials and defaults for everything else.
    #[must_use]
    pub fn new(key: impl Into<String>, hash: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            hash: hash.into(),
            ..Self::default()
        }
    }

    /// Set the default sender.
    #[must_use]
    pub fn sender(mut self, sender: impl Into<String>) -> Self {
        self.sender = Some(sender.into());
        self
    }

    /// Set the API base URL.
    #[must_use]
    pub fn api_url(mut self, url: impl Into<String>) -> Self {
        self.api_url = url.into();
        self
    }
}

impl fmt::Debug for ClientConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClientConfig")
            .field("key", &redacted(&self.key))
            .field("hash", &redacted(&self.hash))
            .field("sender", &self.sender)
            .field("iys", &self.iys)
            .field("api_url", &self.api_url)
            .finish_non_exhaustive()
    }
}

fn redacted(secret: &str) -> &'static str {
    if secret.is_empty() { "<unset>" } else { "<redacted>" }
}

/// İleti Merkezi's answer to a send request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SendReceipt {
    /// Status code, `200` on success.
    pub code: String,
    /// İleti Merkezi's status message.
    pub message: Option<String>,
    /// The order id, used to cancel a scheduled order or to query reports.
    pub order_id: Option<String>,
    /// How many recipient numbers were submitted.
    pub recipients: usize,
}

/// The account balance.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Balance {
    /// TL balance (`amount`), for accounts that work with money credit.
    pub amount: f64,
    /// SMS balance (`sms`), for accounts that work with SMS credit.
    pub sms: i64,
}

/// An async client for the İleti Merkezi JSON API.
///
/// Cloning is cheap and shares the connection pool.
#[derive(Clone)]
pub struct IletimerkeziClient {
    config: ClientConfig,
    client: reqwest::Client,
}

impl fmt::Debug for IletimerkeziClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IletimerkeziClient")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl IletimerkeziClient {
    /// Build a client from the given settings.
    ///
    /// # Errors
    ///
    /// [`Error::Config`] when the HTTP client cannot be built, for example because the proxy URL
    /// is invalid.
    pub fn new(mut config: ClientConfig) -> Result<Self> {
        install_tls_provider();

        config.api_url = config.api_url.trim_end_matches('/').to_owned();

        let mut builder = reqwest::Client::builder()
            .timeout(config.timeout)
            .connect_timeout(config.connect_timeout);

        if let Some(proxy) = config.proxy.as_deref().filter(|proxy| !proxy.is_empty()) {
            let proxy = reqwest::Proxy::all(proxy).map_err(|error| Error::Config(error.without_url().to_string()))?;
            builder = builder.proxy(proxy);
        }

        let client = builder
            .build()
            .map_err(|error| Error::Config(error.without_url().to_string()))?;

        Ok(Self { config, client })
    }

    /// The settings this client was built with.
    #[must_use]
    pub fn config(&self) -> &ClientConfig {
        &self.config
    }

    /// Send one message to one number.
    ///
    /// # Errors
    ///
    /// [`Error::Phone`] for an invalid number, [`ChannelError`] for missing credentials, sender or
    /// text, [`Error::Api`] when İleti Merkezi refuses, [`Error::Http`] when it cannot be reached.
    pub async fn send(&self, number: &str, message: impl Into<IletimerkeziMessage>) -> Result<SendReceipt> {
        self.send_to_many([number], message).await
    }

    /// Send the same text to many numbers in one order.
    ///
    /// # Errors
    ///
    /// See [`send`](Self::send). Any invalid number fails the whole call before any request is made.
    pub async fn send_to_many<I, N>(&self, numbers: I, message: impl Into<IletimerkeziMessage>) -> Result<SendReceipt>
    where
        I: IntoIterator<Item = N>,
        N: AsRef<str>,
    {
        let message = message.into();
        let text = message
            .get_text()
            .filter(|text| !text.is_empty())
            .ok_or(ChannelError::EmptyMessage)?;
        let entries = numbers.into_iter().map(|number| (number, text)).collect::<Vec<_>>();

        self.send_bulk(entries, message.options()).await
    }

    /// Send a different text to each number in one order.
    ///
    /// Numbers sharing a text are grouped into one `message` entry, so the request stays small.
    ///
    /// # Errors
    ///
    /// [`ChannelError::NothingToSend`] for an empty list, otherwise see [`send`](Self::send).
    pub async fn send_bulk<I, N, T>(&self, messages: I, options: &SendOptions) -> Result<SendReceipt>
    where
        I: IntoIterator<Item = (N, T)>,
        N: AsRef<str>,
        T: AsRef<str>,
    {
        self.ensure_credentials()?;

        let mut groups: Vec<(String, Vec<String>)> = Vec::new();
        let mut recipients = 0;

        for (number, text) in messages {
            let text = text.as_ref();

            if text.is_empty() {
                return Err(ChannelError::EmptyMessage.into());
            }

            let number = PhoneNumber::parse(number.as_ref())?.international();

            recipients += 1;

            match groups.iter_mut().find(|(existing, _)| existing == text) {
                Some((_, numbers)) => numbers.push(number),
                None => groups.push((text.to_owned(), vec![number])),
            }
        }

        if groups.is_empty() {
            return Err(ChannelError::NothingToSend.into());
        }

        let sender = self.resolve_sender(options)?;
        let mut message = groups
            .into_iter()
            .map(|(text, numbers)| json!({ "text": text, "receipents": { "number": numbers } }))
            .collect::<Vec<_>>();
        let send_date_time = options
            .send_at
            .map(|at| vec![json!(format_date(at))])
            .unwrap_or_default();
        let iys = options.iys.unwrap_or(self.config.iys);
        let iys_list = options.iys_list.unwrap_or(self.config.iys_list);

        let order = json!({
            "sender": sender,
            "sendDateTime": send_date_time,
            "iys": if iys { "1" } else { "0" },
            "iysList": iys_list.as_str(),
            "message": if message.len() == 1 { message.remove(0) } else { Value::Array(message) },
        });

        if self.config.logging {
            tracing::debug!(sender, recipients, "[LaravelIletimerkezi] Sending SMS");
        }

        let response = self.post("/v1/send-sms/json", Some(("order", order))).await?;

        Ok(SendReceipt {
            code: response.code,
            message: response.message,
            order_id: response.raw.pointer("/response/order/id").and_then(value_to_string),
            recipients,
        })
    }

    /// Resolve the recipient and send, the way the notification channel does.
    ///
    /// The number is the message's own [`to`](IletimerkeziMessage::to) override, else `route`.
    ///
    /// # Errors
    ///
    /// [`ChannelError::MissingRecipient`] when neither is set, otherwise see [`send`](Self::send).
    pub async fn deliver(&self, route: Option<&str>, message: IletimerkeziMessage) -> Result<SendReceipt> {
        let number = message
            .get_to()
            .filter(|number| !number.trim().is_empty())
            .or_else(|| route.filter(|number| !number.trim().is_empty()))
            .ok_or(ChannelError::MissingRecipient)?
            .to_owned();

        self.send(&number, message).await
    }

    /// Cancel a scheduled order by its id. Orders that already started cannot be cancelled.
    ///
    /// # Errors
    ///
    /// [`Error::Api`] with code `455` when the order is unknown or already started, `456` when its
    /// send date has not arrived.
    pub async fn cancel(&self, order_id: &str) -> Result<()> {
        self.ensure_credentials()?;
        self.post("/v1/cancel-order/json", Some(("order", json!({ "id": order_id }))))
            .await?;

        Ok(())
    }

    /// Query the account balance.
    ///
    /// # Errors
    ///
    /// [`Error::Api`] when İleti Merkezi answers with an error code.
    pub async fn balance(&self) -> Result<Balance> {
        self.ensure_credentials()?;

        let response = self.post("/v1/get-balance/json", None).await?;
        let amount = response.raw.pointer("/response/balance/amount");
        let sms = response.raw.pointer("/response/balance/sms");

        Ok(Balance {
            amount: amount.and_then(number_of).unwrap_or(0.0),
            sms: sms.and_then(number_of).map_or(0, |value| value as i64),
        })
    }

    /// List the approved sender names of the account.
    ///
    /// # Errors
    ///
    /// [`Error::Api`] when İleti Merkezi answers with an error code.
    pub async fn senders(&self) -> Result<Vec<String>> {
        self.ensure_credentials()?;

        let response = self.post("/v1/get-sender/json", None).await?;

        Ok(match response.raw.pointer("/response/senders/sender") {
            Some(Value::Array(items)) => items.iter().filter_map(value_to_string).collect(),
            Some(single) => value_to_string(single).into_iter().collect(),
            None => Vec::new(),
        })
    }

    fn ensure_credentials(&self) -> Result<()> {
        if self.config.key.is_empty() || self.config.hash.is_empty() {
            return Err(ChannelError::MissingCredentials.into());
        }

        Ok(())
    }

    fn resolve_sender<'a>(&'a self, options: &'a SendOptions) -> Result<&'a str> {
        options
            .sender
            .as_deref()
            .or(self.config.sender.as_deref())
            .map(str::trim)
            .filter(|sender| !sender.is_empty())
            .ok_or_else(|| ChannelError::MissingSender.into())
    }

    async fn post(&self, path: &str, extra: Option<(&str, Value)>) -> Result<Response> {
        let mut request = Map::new();

        request.insert(
            "authentication".into(),
            json!({ "key": self.config.key, "hash": self.config.hash }),
        );

        if let Some((name, value)) = extra {
            request.insert(name.into(), value);
        }

        let url = format!("{}{path}", self.config.api_url);
        let response = self
            .client
            .post(url)
            .json(&json!({ "request": Value::Object(request) }))
            .send()
            .await?;
        let status = response.status();
        let bytes = response.bytes().await?;
        let raw: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        let code = raw.pointer("/response/status/code").and_then(value_to_string);
        let message = raw
            .pointer("/response/status/message")
            .and_then(Value::as_str)
            .map(str::to_owned);

        if code.as_deref() == Some("200") {
            return Ok(Response {
                code: "200".to_owned(),
                message,
                raw,
            });
        }

        let code = code.unwrap_or_else(|| status.as_u16().to_string());

        Err(ApiError::new(code, message).with_http_status(status.as_u16()).into())
    }
}

struct Response {
    code: String,
    message: Option<String>,
    raw: Value,
}

fn value_to_string(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

fn number_of(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.trim().replace(',', ".").parse().ok(),
        _ => None,
    }
}

/// `dd/MM/yyyy HH:mm`, the `sendDateTime` format.
fn format_date(at: DateTime) -> String {
    at.strftime("%d/%m/%Y %H:%M").to_string()
}

fn install_tls_provider() {
    static INSTALL: Once = Once::new();

    // reqwest is built without a crypto provider and panics building any client without one, so
    // install ring unless the application already chose a provider.
    INSTALL.call_once(|| {
        if rustls::crypto::CryptoProvider::get_default().is_none() {
            // rustls deprecates the ring provider (no post-quantum key exchange), but the
            // alternative compiles aws-lc's C sources, which laravel-rust avoids too.
            #[allow(deprecated)]
            let _ = rustls::crypto::ring::default_provider().install_default();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_use_the_documented_format() {
        assert_eq!(
            format_date(jiff::civil::date(2026, 12, 4).at(9, 5, 0, 0)),
            "04/12/2026 09:05"
        );
    }

    #[test]
    fn numbers_are_read_from_strings_and_numbers() {
        assert_eq!(number_of(&json!("18343")), Some(18343.0));
        assert_eq!(number_of(&json!(1.5)), Some(1.5));
        assert_eq!(number_of(&json!(null)), None);
    }

    #[test]
    fn credentials_are_not_in_debug_output() {
        let config = ClientConfig::new("secret-key", "secret-hash");
        let debug = format!("{config:?}");

        assert!(!debug.contains("secret-key"));
        assert!(!debug.contains("secret-hash"));
    }
}
