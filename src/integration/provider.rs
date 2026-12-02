use ::laravel::config::{Config, Env};
use ::laravel::container::Registrar;
use ::laravel::foundation::ServiceProvider;

use crate::client::IletimerkeziClient;
use crate::integration::config::IletimerkeziConfig;

/// Registers the `iletimerkezi` config section, the [`IletimerkeziClient`] singleton and `iletimerkezi:test`.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(laravel_iletimerkezi::IletimerkeziServiceProvider);
/// })
/// ```
///
/// Resolve the client anywhere with `laravel::resolve::<IletimerkeziClient>().await?` or
/// `Inject<IletimerkeziClient>`.
#[derive(Debug, Clone, Copy, Default)]
pub struct IletimerkeziServiceProvider;

impl ServiceProvider for IletimerkeziServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| {
            let settings = app.config().section::<IletimerkeziConfig>();

            Ok(IletimerkeziClient::new(settings.client_config())?)
        });

        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
