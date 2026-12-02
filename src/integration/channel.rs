use ::laravel::notification;

use crate::client::IletimerkeziClient;
use crate::message::IletimerkeziMessage;

/// The `iletimerkezi` notification channel.
///
/// A notification builds an [`IletimerkeziMessage`] with `#[via(Iletimerkezi)]`, and the notifiable
/// implements `Receives<Iletimerkezi>` to return its phone number (any Turkish format: `0532...`,
/// `+90532...`, `532...`). The message's own [`to`](IletimerkeziMessage::to) wins over the route.
/// Return `None` from `route` to skip SMS for that notifiable. Oversized texts are refused by
/// İleti Merkezi itself (code 453).
#[derive(Debug, Clone, Copy)]
pub struct Iletimerkezi;

#[notification::channel(name = "iletimerkezi")]
impl Iletimerkezi {
    async fn send(route: String, message: IletimerkeziMessage) -> ::laravel::Result<()> {
        let client = ::laravel::resolve::<IletimerkeziClient>().await?;

        client.deliver(Some(&route), message).await?;

        Ok(())
    }

    fn check(message: &IletimerkeziMessage) -> ::laravel::Result<()> {
        if message.get_text().unwrap_or_default().is_empty() {
            return Err(::laravel::abort_with(500, "an İleti Merkezi message needs text"));
        }

        Ok(())
    }
}
