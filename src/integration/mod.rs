//! The Laravel Rust integration, behind the `laravel` feature.
//!
//! Everything that touches the framework's API lives in this module so beta changes stay local.
//! The core ([`crate::IletimerkeziClient`], [`crate::IletimerkeziMessage`]) never depends on it.

mod channel;
mod command;
mod config;
mod provider;

pub use channel::Iletimerkezi;
pub use config::IletimerkeziConfig;
pub use provider::IletimerkeziServiceProvider;
