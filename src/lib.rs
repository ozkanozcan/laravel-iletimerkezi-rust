//! İleti Merkezi SMS notifications for [Laravel Rust](https://laravel.com/rust).
//!
//! The crate has two layers:
//!
//! - The **core** ([`IletimerkeziClient`], [`IletimerkeziMessage`], [`PhoneNumber`], [`Error`])
//!   does not depend on any framework and compiles with `--no-default-features`.
//! - The **`laravel` feature** (on by default) adds the integration in [`integration`]: a config
//!   section, the [`IletimerkeziServiceProvider`], the `iletimerkezi` notification channel and the
//!   `iletimerkezi:test` command.
//!
//! The key and hash are never logged, and message texts are never logged.

mod client;
mod error;
mod message;
pub mod messages;
mod phone;

#[cfg(feature = "laravel")]
pub mod integration;

pub use client::{Balance, ClientConfig, DEFAULT_API_URL, IletimerkeziClient, SendReceipt};
pub use error::{ApiError, ChannelError, Error, Result};
pub use message::{IletimerkeziMessage, IysList, SendOptions, UnknownIysList};
pub use phone::{PhoneError, PhoneNumber, normalize as normalize_phone};

#[cfg(feature = "laravel")]
pub use integration::{Iletimerkezi, IletimerkeziConfig, IletimerkeziServiceProvider};
