//! The Laravel Rust integration: provider, config section, container, channel and `iletimerkezi:test`.
#![cfg(feature = "laravel")]

use std::sync::Arc;

use laravel::foundation::ApplicationBuilder;
use laravel::notification;
use laravel::notification::Receives;
use laravel::testing::prelude::*;
use laravel_iletimerkezi::{
    Iletimerkezi, IletimerkeziClient, IletimerkeziConfig, IletimerkeziMessage, IletimerkeziServiceProvider, IysList,
};
use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const HASH: &str = "secret-hash";

struct User {
    name: &'static str,
    phone: Option<&'static str>,
}

impl Receives<Iletimerkezi> for User {
    fn route(&self) -> Option<String> {
        self.phone.map(str::to_owned)
    }
}

struct Shipped {
    order: &'static str,
}

#[notification]
impl Shipped {
    #[via(Iletimerkezi)]
    fn iletimerkezi(&self, user: &User) -> IletimerkeziMessage {
        IletimerkeziMessage::create(format!("{}, {} yola çıktı", user.name, self.order))
    }
}

struct Overridden;

#[notification]
impl Overridden {
    #[via(Iletimerkezi)]
    fn iletimerkezi(&self, _user: &User) -> IletimerkeziMessage {
        IletimerkeziMessage::create("Hi").to("0544 123 45 67")
    }
}

struct Empty;

#[notification]
impl Empty {
    #[via(Iletimerkezi)]
    fn iletimerkezi(&self, _user: &User) -> IletimerkeziMessage {
        IletimerkeziMessage::new()
    }
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(IletimerkeziServiceProvider);
        })
        .with_envs([
            ("ILETIMERKEZI_KEY", "the-key"),
            ("ILETIMERKEZI_HASH", HASH),
            ("ILETIMERKEZI_SENDER", "MYBRAND"),
        ])
}

fn mocked(server: &MockServer) -> ApplicationBuilder {
    configure().with_env("ILETIMERKEZI_API_URL", server.uri())
}

fn create() -> Application {
    configure().create()
}

fn balance_answer(sms: &str) -> Value {
    json!({ "response": {
        "status": { "code": "200", "message": "ok" },
        "balance": { "amount": "0", "sms": sms },
    } })
}

fn accepted() -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(
        json!({ "response": { "status": { "code": "200", "message": "ok" }, "order": { "id": "321" } } }),
    )
}

#[laravel::test(app = create)]
async fn the_client_is_resolved_from_the_container(app: Application) -> laravel::Result<()> {
    let client = app.resolve::<IletimerkeziClient>().await;

    assert_eq!(client.config().key, "the-key");
    assert_eq!(client.config().sender.as_deref(), Some("MYBRAND"));

    Ok(())
}

#[laravel::test(app = create)]
async fn the_client_is_a_singleton(app: Application) -> laravel::Result<()> {
    let first: Arc<IletimerkeziClient> = app.resolve::<IletimerkeziClient>().await.into();
    let second: Arc<IletimerkeziClient> = app.resolve::<IletimerkeziClient>().await.into();

    assert!(Arc::ptr_eq(&first, &second));

    Ok(())
}

#[laravel::test]
async fn the_config_section_reads_the_environment_variables() {
    let app = configure()
        .with_envs([
            ("ILETIMERKEZI_IYS", "false"),
            ("ILETIMERKEZI_IYS_LIST", "TACIR"),
            ("ILETIMERKEZI_API_URL", "https://mirror.example"),
            ("ILETIMERKEZI_TIMEOUT", "5"),
            ("ILETIMERKEZI_CONNECT_TIMEOUT", "2"),
            ("ILETIMERKEZI_LOGGING", "true"),
        ])
        .create();

    let section = app.config().section::<IletimerkeziConfig>().clone();
    let settings = section.client_config();

    assert_eq!(settings.key, "the-key");
    assert!(!settings.iys);
    assert_eq!(settings.iys_list, IysList::Tradesperson);
    assert_eq!(settings.api_url, "https://mirror.example");
    assert_eq!(settings.timeout.as_secs(), 5);
    assert_eq!(settings.connect_timeout.as_secs(), 2);
    assert!(settings.logging);
    assert!(!format!("{section:?}").contains(HASH));
}

#[laravel::test]
async fn the_config_section_has_defaults() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(IletimerkeziServiceProvider);
        })
        .create();

    let settings = app.config().section::<IletimerkeziConfig>().client_config();

    assert_eq!(settings.key, "");
    assert_eq!(settings.sender, None);
    assert!(settings.iys);
    assert_eq!(settings.iys_list, IysList::Individual);
    assert_eq!(settings.api_url, "https://api.iletimerkezi.com");
    assert_eq!(settings.timeout.as_secs(), 30);
    assert!(!settings.logging);
}

#[laravel::test(app = create)]
async fn the_channel_sends_the_notification_message_to_the_notifiable(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let fake = notification::fake();
    let user = User {
        name: "Ayşe",
        phone: Some("0532 123 45 67"),
    };

    notification::to(&user).send(Shipped { order: "A-1" }).await?;

    fake.assert_sent_to::<Shipped>(&user);
    fake.assert_sent_to_where::<Shipped>(&user, |sent| {
        sent.message::<Iletimerkezi>()
            .is_some_and(|message| message.get_text() == Some("Ayşe, A-1 yola çıktı"))
    });

    Ok(())
}

#[laravel::test(app = create)]
async fn a_notifiable_without_a_route_is_skipped(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let fake = notification::fake();
    let user = User {
        name: "Ayşe",
        phone: None,
    };

    notification::to(&user).send(Shipped { order: "A-1" }).await?;

    fake.assert_nothing_sent();

    Ok(())
}

async fn first_body(server: &MockServer) -> Value {
    let requests = server.received_requests().await.unwrap_or_default();

    requests
        .first()
        .and_then(|request| serde_json::from_slice(&request.body).ok())
        .unwrap_or_default()
}

#[laravel::test]
async fn a_real_send_posts_to_the_normalized_number() -> laravel::Result<()> {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/send-sms/json"))
        .respond_with(accepted())
        .expect(1)
        .mount(&server)
        .await;

    let app = mocked(&server).create();
    let user = User {
        name: "Ayşe",
        phone: Some("+90 532 123 45 67"),
    };

    app.scope(async || notification::to(&user).send(Shipped { order: "A-1" }).await)
        .await?;

    let body = first_body(&server).await;

    let order = &body["request"]["order"];

    assert_eq!(body["request"]["authentication"]["key"], "the-key");
    assert_eq!(order["sender"], "MYBRAND");
    assert_eq!(order["iys"], "1");
    assert_eq!(order["message"]["receipents"]["number"][0], "905321234567");
    assert_eq!(order["message"]["text"], "Ayşe, A-1 yola çıktı");

    Ok(())
}

#[laravel::test]
async fn the_message_number_wins_over_the_route() -> laravel::Result<()> {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(accepted())
        .mount(&server)
        .await;

    let app = mocked(&server).create();
    let user = User {
        name: "Ayşe",
        phone: Some("5321234567"),
    };

    app.scope(async || notification::to(&user).send(Overridden).await)
        .await?;

    assert_eq!(
        first_body(&server).await["request"]["order"]["message"]["receipents"]["number"][0],
        "905441234567"
    );

    Ok(())
}

#[laravel::test]
async fn an_invalid_number_fails_before_calling_iletimerkezi() {
    let server = MockServer::start().await;
    let app = mocked(&server).create();
    let user = User {
        name: "Ayşe",
        phone: Some("12345"),
    };

    let result = app
        .scope(async || notification::to(&user).send(Shipped { order: "A-1" }).await)
        .await;

    assert!(result.is_err_and(|error| error.to_string().contains("not a valid Turkish mobile number")));
    assert!(server.received_requests().await.unwrap_or_default().is_empty());
}

#[laravel::test]
async fn a_message_without_text_is_refused_where_it_is_built() {
    let app = configure().create();
    let user = User {
        name: "Ayşe",
        phone: Some("5321234567"),
    };

    let result = app.scope(async || notification::to(&user).send(Empty).await).await;

    assert!(result.is_err_and(|error| error.to_string().contains("needs text")));
}

#[laravel::test]
async fn the_test_command_reports_the_balance_and_sends_a_message() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/get-balance/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(balance_answer("42")))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/get-sender/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "response": {
            "status": { "code": "200", "message": "ok" },
            "senders": { "sender": ["APITEST", "eMarka"] },
        } })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/send-sms/json"))
        .respond_with(accepted())
        .mount(&server)
        .await;

    let app = mocked(&server).create();

    app.command("iletimerkezi:test --to=05321234567 --message=hello")
        .await
        .assert_successful()
        .assert_output_contains("Balance (SMS): 42")
        .assert_output_contains("Senders: APITEST, eMarka")
        .assert_error_output_contains("successfully");

    let requests = server.received_requests().await.unwrap_or_default();
    let body: Value = serde_json::from_slice(&requests[2].body).unwrap_or_default();

    assert_eq!(body["request"]["order"]["message"]["text"], "hello");
}

#[laravel::test]
async fn the_test_command_skips_sending_without_a_number() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(balance_answer("1")))
        .mount(&server)
        .await;

    let app = mocked(&server).create();

    app.command("iletimerkezi:test")
        .await
        .assert_successful()
        .assert_error_output_contains("No number provided");

    assert_eq!(server.received_requests().await.unwrap_or_default().len(), 2);
}

#[laravel::test]
async fn the_test_command_fails_when_iletimerkezi_rejects_the_credentials() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(406).set_body_json(
            json!({ "response": { "status": { "code": "401", "message": "Üyelik bilgileri hatalı" } } }),
        ))
        .mount(&server)
        .await;

    let app = mocked(&server).create();

    app.command("iletimerkezi:test")
        .await
        .assert_failed()
        .assert_error_output_contains("Could not connect to İleti Merkezi");
}

#[laravel::test]
async fn the_test_command_fails_when_the_message_is_refused() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/get-balance/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(balance_answer("1")))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/send-sms/json"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "response": { "status": { "code": "450", "message": "x" } } })),
        )
        .mount(&server)
        .await;

    let app = mocked(&server).create();

    app.command("iletimerkezi:test --to=5321234567")
        .await
        .assert_failed()
        .assert_error_output_contains("Failed to send test SMS");
}
