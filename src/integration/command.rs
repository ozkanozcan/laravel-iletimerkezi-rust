use ::laravel::console::{Console, command};
use ::laravel::container::Inject;

use crate::client::IletimerkeziClient;
use crate::message::IletimerkeziMessage;

const DEFAULT_TEST_MESSAGE: &str = "Laravel İleti Merkezi: yapılandırmanız doğru, SMS gönderimi hazır.";

/// Check your İleti Merkezi configuration: query the balance and senders, optionally send a test SMS.
#[command("iletimerkezi:test")]
pub async fn iletimerkezi_test(
    /// Send a test SMS to this number.
    #[arg(long)]
    to: Option<String>,
    /// Custom test message.
    #[arg(long)]
    message: Option<String>,
    console: &mut Console,
    client: Inject<IletimerkeziClient>,
) -> u8 {
    console.info("Testing İleti Merkezi connection...");

    match client.balance().await {
        Ok(balance) => {
            console.new_line();
            console.line(format!("Balance (TL): {}", balance.amount));
            console.line(format!("Balance (SMS): {}", balance.sms));
        }
        Err(error) => {
            console.error(format!("Could not connect to İleti Merkezi: {error}"));

            return 1;
        }
    }

    match client.senders().await {
        Ok(senders) => console.line(format!("Senders: {}", senders.join(", "))),
        Err(error) => console.warn(format!("Could not list senders: {error}")),
    }

    console.new_line();

    let Some(to) = to.filter(|to| !to.is_empty()) else {
        console.warn("No number provided. Pass --to=05XXXXXXXXX to send a test SMS. Skipping message send.");

        return 0;
    };

    let text = message
        .filter(|message| !message.is_empty())
        .unwrap_or_else(|| DEFAULT_TEST_MESSAGE.to_owned());

    match client.send(&to, IletimerkeziMessage::create(text)).await {
        Ok(receipt) => {
            console.success(format!(
                "Test SMS sent to [{to}] successfully (order id: {}).",
                receipt.order_id.as_deref().unwrap_or("unknown")
            ));

            0
        }
        Err(error) => {
            console.error(format!("Failed to send test SMS: {error}"));

            1
        }
    }
}
