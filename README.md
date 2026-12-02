# laravel-iletimerkezi

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. See [all OzSuite packages](#ozsuite-packages).

[İleti Merkezi](https://www.iletimerkezi.com) SMS notifications for [Laravel Rust](https://laravel.com/rust), with a
standalone JSON API client you can use without the framework. It is the Rust counterpart of the PHP package
[`iletimerkezi/iletimerkezi-laravel`](https://github.com/iletimerkezi/iletimerkezi-laravel).

> **Beta notice.** Laravel Rust (`laravel-rust` 0.1.x) is pre-1.0 and its API may change. All framework code in this
> crate lives in the `integration` module behind the `laravel` feature, so a framework change only touches that
> layer. The client, message builder and phone normalization do not depend on the framework.

## Installation

```shell
cargo add laravel-iletimerkezi
```

Use only the client, without Laravel Rust:

```shell
cargo add laravel-iletimerkezi --no-default-features
```

## Register the provider

Laravel Rust has no package auto-discovery. Add the provider in `src/app.rs`:

```rust
use laravel::Application;
use laravel_iletimerkezi::IletimerkeziServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(IletimerkeziServiceProvider);
})
```

The provider registers the `iletimerkezi` config section, an `IletimerkeziClient` singleton, the `iletimerkezi`
notification channel and the `iletimerkezi:test` command.

## Configuration

Enable API access in the İleti Merkezi panel (Settings, Security, Access Permissions), create an API key and put the
settings in `.env`:

| Variable | Default | Meaning |
| --- | --- | --- |
| `ILETIMERKEZI_KEY` | empty | API key. Never logged, redacted from `Debug`. |
| `ILETIMERKEZI_HASH` | empty | API hash. Never logged, redacted from `Debug`. |
| `ILETIMERKEZI_SENDER` | none | Approved sender, at most 11 characters, no Turkish characters. Required to send. |
| `ILETIMERKEZI_IYS` | `true` | Check messages against İYS. Commercial messages must be checked by law. |
| `ILETIMERKEZI_IYS_LIST` | `BIREYSEL` | İYS list: `BIREYSEL` or `TACIR`. |
| `ILETIMERKEZI_API_URL` | `https://api.iletimerkezi.com` | API base URL, for proxies and tests. |
| `ILETIMERKEZI_TIMEOUT` | `30` | Request timeout in seconds. |
| `ILETIMERKEZI_CONNECT_TIMEOUT` | `10` | Connect timeout in seconds. |
| `ILETIMERKEZI_PROXY` | none | Proxy URL. |
| `ILETIMERKEZI_LOGGING` | `false` | Debug log line per send (message texts are never logged). |

Set `ILETIMERKEZI_IYS=false` for non-commercial messages such as one-time codes; with `true` İleti Merkezi checks the
recipient's İYS consent. The İYS brand code itself is set in the İleti Merkezi panel (status `470` reminds you), not
in the request.

## Notifications

```rust
use laravel::notification::{self, Receives};
use laravel_iletimerkezi::{Iletimerkezi, IletimerkeziMessage};

impl Receives<Iletimerkezi> for User {
    fn route(&self) -> Option<String> {
        self.phone.clone() // 0532 123 45 67, +90 532 123 45 67, 532... all work
    }
}

struct OrderShipped { number: String }

#[notification]
impl OrderShipped {
    #[via(Iletimerkezi)]
    fn iletimerkezi(&self, _user: &User) -> IletimerkeziMessage {
        IletimerkeziMessage::create(format!("{} numaralı siparişiniz yola çıktı.", self.number))
            // .sender("OTHERBRAND")
            // .iys(false)
            // .send_at(jiff::civil::date(2026, 12, 24).at(9, 30, 0, 0))
    }
}

notification::to(&user).send(OrderShipped { number: "A-1042".into() }).await?;
```

A message's own `.to(..)` wins over the notifiable's route. Return `None` from `route` to skip SMS for that user.

## Plain Rust

```rust
use laravel_iletimerkezi::{ClientConfig, IletimerkeziClient, SendOptions};

let client = IletimerkeziClient::new(ClientConfig::new("key", "hash").sender("MYBRAND"))?;

let receipt = client.send("0532 123 45 67", "Merhaba").await?;
client.send_to_many(["05321234567", "+905441234567"], "Kampanya başladı").await?;

// A different text per number, in one order.
client.send_bulk([("5321234567", "Ayşe, 10 TL"), ("5441234567", "Mehmet, 20 TL")], &SendOptions::new()).await?;

// Cancel a scheduled order, balance, approved senders.
client.cancel(receipt.order_id.as_deref().unwrap_or_default()).await?;
let balance = client.balance().await?;
let senders = client.senders().await?;
```

`iletimerkezi:test` shows the balance and the approved senders and, with `--to=05XXXXXXXXX`, sends a test SMS.

## Errors

`laravel_iletimerkezi::Error` separates `ApiError` (İleti Merkezi answered with a status code), `ChannelError`
(missing credentials, sender or recipient, empty text), `PhoneError` (not a Turkish mobile number) and transport
errors. Documented codes map to readable messages: `error.message()` in English, `error.message_tr()` in Turkish
(İleti Merkezi's own wording), `error.code()` for the raw code, plus helpers such as `is_auth_error()` (401),
`is_insufficient_balance()` (402), `is_invalid_sender()` (450) and `is_duplicate()` (451). The Turkish strings of the
crate's own errors are constants in `laravel_iletimerkezi::messages::tr`.

## Feature flags

- `laravel` (default): config section, service provider, `iletimerkezi` channel and `iletimerkezi:test`.

## Testing

Tests never call İleti Merkezi; they use a local mock server. Use `laravel::notification::fake()` in your own tests
to assert on `IletimerkeziMessage`s without sending.

## Verification status

Implemented from the official API documentation (source of the docs site:
<https://github.com/iletimerkezi/apidocs-website>, published at <https://www.toplusmsapi.com>):

- `POST https://api.iletimerkezi.com/v1/send-sms/json` with `request.authentication.{key,hash}` and
  `request.order.{sender, sendDateTime, iys, iysList, message{text, receipents{number[]}}}`; `message` as an array for
  different texts; `sendDateTime` as `dd/MM/yyyy HH:mm`.
- `POST /v1/cancel-order/json`, `/v1/get-balance/json` (`balance.amount`, `balance.sms`), `/v1/get-sender/json`
  (`senders.sender[]`).
- The status code table ("Durum Kodları ve Mesajları").

Not verified against a live account: this crate was written from the documentation only. The numbers are sent as
`905XXXXXXXXX` (one of the documented formats). The JSON API has no separate field for an İYS brand code or a
Turkish-character flag; Turkish text is plain UTF-8.

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan.

| Crate | What it does |
|---|---|
| [laravel-telegram](https://crates.io/crates/laravel-telegram) | Telegram Bot notification channel |
| [laravel-whatsapp](https://crates.io/crates/laravel-whatsapp) | WhatsApp Business Cloud API notification channel |
| [laravel-twilio](https://crates.io/crates/laravel-twilio) | Twilio SMS, MMS, WhatsApp and voice notifications |
| [laravel-netgsm](https://crates.io/crates/laravel-netgsm) | NetGSM SMS notifications (Turkey) |
| **laravel-iletimerkezi** | İleti Merkezi SMS notifications (Turkey) |
| [laravel-qrcode](https://crates.io/crates/laravel-qrcode) | QR codes as SVG or PNG |
| [laravel-barcode](https://crates.io/crates/laravel-barcode) | 1D barcodes: Code 128, EAN, UPC and more |
| [laravel-sqids](https://crates.io/crates/laravel-sqids) | Short, unique ids with Sqids |
| [laravel-hashids](https://crates.io/crates/laravel-hashids) | Hashids, compatible with PHP vinkla/hashids |
| [laravel-captcha](https://crates.io/crates/laravel-captcha) | reCAPTCHA, Cloudflare Turnstile and hCaptcha |
| [laravel-geoip](https://crates.io/crates/laravel-geoip) | IP geolocation with MaxMind, ipinfo and ip-api |
| [laravel-breadcrumbs](https://crates.io/crates/laravel-breadcrumbs) | Breadcrumbs with HTML and JSON-LD output |
| [laravel-slug](https://crates.io/crates/laravel-slug) | URL slugs for models, Turkish-aware |

## License

MIT. See [LICENSE](LICENSE).

---

# Türkçe

[İleti Merkezi](https://www.iletimerkezi.com) SMS bildirimleri, [Laravel Rust](https://laravel.com/rust) için.
Çerçeveden bağımsız çalışan bir JSON API istemcisi de içerir. PHP tarafındaki
`iletimerkezi/iletimerkezi-laravel` paketinin Rust karşılığıdır. Laravel Rust henüz beta aşamasındadır.

## Kurulum

```shell
cargo add laravel-iletimerkezi
```

`src/app.rs` içinde provider'ı ekleyin:

```rust
Application::configure().with_providers(|providers| {
    providers.add(laravel_iletimerkezi::IletimerkeziServiceProvider);
})
```

Panelden API erişimine izin verip bir anahtar oluşturun, sonra `.env` dosyasına yazın:

```
ILETIMERKEZI_KEY=anahtar
ILETIMERKEZI_HASH=hash
ILETIMERKEZI_SENDER=MARKANIZ
```

## Kullanım

`Receives<Iletimerkezi>` ile alıcının telefonunu verin (`0532...`, `+90532...`, `532...` biçimlerinin hepsi kabul
edilir) ve `#[via(Iletimerkezi)]` ile `IletimerkeziMessage` döndürün. Ticari mesajlar İYS üzerinden sorgulanmalıdır
(`ILETIMERKEZI_IYS=true`, varsayılan); tek kullanımlık kod gibi ticari olmayan mesajlar için `.iys(false)` kullanın.
İleri tarihli gönderim için `.send_at(..)` vardır. Bir metni birçok numaraya (`send_to_many`) ya da her numaraya ayrı
metin (`send_bulk`) gönderebilir, ileri tarihli siparişi `cancel` ile iptal edebilir, `balance` ile bakiyeyi
sorgulayabilirsiniz.

Hatalar durum kodlarına göre okunabilir mesajlara çevrilir: `error.message()` İngilizce, `error.message_tr()`
Türkçe döner. Yapılandırmanızı denemek için `iletimerkezi:test --to=05XXXXXXXXX` komutunu çalıştırın.

Canlı hesapla doğrulanmadığı için kod yalnızca resmi belgelere dayanır; ayrıntılar yukarıdaki "Verification status"
bölümündedir. İYS marka kodu istekle değil, İleti Merkezi panelinden ayarlanır.
