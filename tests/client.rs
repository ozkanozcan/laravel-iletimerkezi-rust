//! The framework-independent client against a mock İleti Merkezi server.

use laravel_iletimerkezi::{
    ChannelError, ClientConfig, Error, IletimerkeziClient, IletimerkeziMessage, IysList, PhoneError, SendOptions,
};
use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer) -> IletimerkeziClient {
    let config = ClientConfig::new("the-key", "the-hash")
        .sender("MYBRAND")
        .api_url(server.uri());

    IletimerkeziClient::new(config).unwrap_or_else(|error| panic!("client: {error}"))
}

async fn body_of(server: &MockServer, index: usize) -> Value {
    let requests = server.received_requests().await.unwrap_or_default();

    requests
        .get(index)
        .and_then(|request| serde_json::from_slice(&request.body).ok())
        .unwrap_or_default()
}

fn status(code: Value, message: &str) -> Value {
    json!({ "response": { "status": { "code": code, "message": message } } })
}

async fn answer(server: &MockServer, endpoint: &str, body: Value) {
    Mock::given(method("POST"))
        .and(path(endpoint))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(server)
        .await;
}

fn sent_order(id: &str) -> Value {
    json!({ "response": {
        "status": { "code": "200", "message": "İşlem başarılı" },
        "order": { "id": id },
    } })
}

#[tokio::test]
async fn a_single_send_posts_the_documented_body() {
    let server = MockServer::start().await;

    answer(&server, "/v1/send-sms/json", sent_order("12323232")).await;

    let receipt = client(&server)
        .send("0532 123 45 67", "Şifreniz: ğüşiöç")
        .await
        .unwrap_or_else(|error| panic!("send: {error}"));

    assert_eq!(receipt.order_id.as_deref(), Some("12323232"));
    assert_eq!(receipt.recipients, 1);
    assert_eq!(
        body_of(&server, 0).await,
        json!({ "request": {
            "authentication": { "key": "the-key", "hash": "the-hash" },
            "order": {
                "sender": "MYBRAND",
                "sendDateTime": [],
                "iys": "1",
                "iysList": "BIREYSEL",
                "message": {
                    "text": "Şifreniz: ğüşiöç",
                    "receipents": { "number": ["905321234567"] },
                },
            },
        } })
    );
}

#[tokio::test]
async fn one_text_to_many_numbers_is_one_message_with_many_recipients() {
    let server = MockServer::start().await;

    answer(&server, "/v1/send-sms/json", sent_order("1")).await;

    let receipt = client(&server)
        .send_to_many(["05321234567", "+905441234567"], IletimerkeziMessage::create("Merhaba"))
        .await
        .unwrap_or_else(|error| panic!("send: {error}"));

    assert_eq!(receipt.recipients, 2);
    assert_eq!(
        body_of(&server, 0).await["request"]["order"]["message"]["receipents"]["number"],
        json!(["905321234567", "905441234567"])
    );
}

#[tokio::test]
async fn bulk_groups_recipients_by_text_into_a_message_array() {
    let server = MockServer::start().await;

    answer(&server, "/v1/send-sms/json", sent_order("1")).await;

    client(&server)
        .send_bulk(
            [
                ("5321234567", "Ayşe, 10 TL"),
                ("5441234567", "Mehmet, 20 TL"),
                ("5331234567", "Ayşe, 10 TL"),
            ],
            &SendOptions::new().sender("OTHER"),
        )
        .await
        .unwrap_or_else(|error| panic!("send: {error}"));

    let order = &body_of(&server, 0).await["request"]["order"];

    assert_eq!(order["sender"], "OTHER");
    assert_eq!(order["message"][0]["text"], "Ayşe, 10 TL");
    assert_eq!(
        order["message"][0]["receipents"]["number"],
        json!(["905321234567", "905331234567"])
    );
    assert_eq!(order["message"][1]["text"], "Mehmet, 20 TL");
}

#[tokio::test]
async fn schedule_and_iys_options_are_sent() {
    let server = MockServer::start().await;

    answer(&server, "/v1/send-sms/json", sent_order("1")).await;

    let message = IletimerkeziMessage::create("hi")
        .send_at(jiff::civil::date(2026, 12, 24).at(9, 5, 0, 0))
        .iys(false)
        .iys_list(IysList::Tradesperson);

    client(&server)
        .send("5321234567", message)
        .await
        .unwrap_or_else(|error| panic!("send: {error}"));

    let order = &body_of(&server, 0).await["request"]["order"];

    assert_eq!(order["sendDateTime"], json!(["24/12/2026 09:05"]));
    assert_eq!(order["iys"], "0");
    assert_eq!(order["iysList"], "TACIR");
}

#[tokio::test]
async fn documented_error_codes_become_readable_errors() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(status(json!(401), "Üyelik bilgileri hatalı")))
        .mount(&server)
        .await;

    let error = client(&server).send("5321234567", "hi").await.err();

    let Some(Error::Api(error)) = error else {
        panic!("expected an API error");
    };

    assert_eq!(error.code(), "401");
    assert!(error.is_auth_error());
    assert!(error.message().contains("Invalid credentials"));
    assert_eq!(error.message_tr(), "Üyelik bilgileri hatalı");
    assert!(error.to_string().starts_with("İleti Merkezi API Error [401]"));
    assert!(!error.to_string().contains("the-hash"));
}

#[tokio::test]
async fn a_duplicate_order_is_recognized() {
    let server = MockServer::start().await;

    answer(
        &server,
        "/v1/send-sms/json",
        status(json!("451"), "Tekrar eden sipariş"),
    )
    .await;

    assert!(matches!(
        client(&server).send("5321234567", "hi").await,
        Err(Error::Api(ref api)) if api.is_duplicate()
    ));
}

#[tokio::test]
async fn an_unparseable_answer_uses_the_http_status() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(503).set_body_string("<html>down</html>"))
        .mount(&server)
        .await;

    let error = client(&server).send("5321234567", "hi").await.err();

    assert_eq!(error.as_ref().and_then(Error::status_code), Some("503"));
    assert!(matches!(error, Some(Error::Api(ref api)) if api.http_status() == Some(503)));
}

#[tokio::test]
async fn invalid_input_fails_before_any_request() {
    let server = MockServer::start().await;
    let client = client(&server);

    assert!(matches!(
        client.send("2121234567", "hi").await,
        Err(Error::Phone(PhoneError::Invalid(_)))
    ));
    assert!(matches!(
        client.send("5321234567", "").await,
        Err(Error::Channel(ChannelError::EmptyMessage))
    ));
    assert!(matches!(
        client.send_bulk(Vec::<(&str, &str)>::new(), &SendOptions::new()).await,
        Err(Error::Channel(ChannelError::NothingToSend))
    ));

    let no_sender = IletimerkeziClient::new(ClientConfig::new("k", "h").api_url(server.uri()))
        .unwrap_or_else(|error| panic!("client: {error}"));

    assert!(matches!(
        no_sender.send("5321234567", "hi").await,
        Err(Error::Channel(ChannelError::MissingSender))
    ));

    let no_credentials = IletimerkeziClient::new(ClientConfig::default().sender("S").api_url(server.uri()))
        .unwrap_or_else(|error| panic!("client: {error}"));

    assert!(matches!(
        no_credentials.send("5321234567", "hi").await,
        Err(Error::Channel(ChannelError::MissingCredentials))
    ));
    assert!(server.received_requests().await.unwrap_or_default().is_empty());
}

#[tokio::test]
async fn deliver_prefers_the_message_number_over_the_route() {
    let server = MockServer::start().await;

    answer(&server, "/v1/send-sms/json", sent_order("1")).await;

    let client = client(&server);

    client
        .deliver(Some("5321234567"), IletimerkeziMessage::create("a").to("5441234567"))
        .await
        .unwrap_or_else(|error| panic!("deliver: {error}"));
    client
        .deliver(Some("5321234567"), IletimerkeziMessage::create("b"))
        .await
        .unwrap_or_else(|error| panic!("deliver: {error}"));

    let number = |body: &Value| body["request"]["order"]["message"]["receipents"]["number"][0].clone();

    assert_eq!(number(&body_of(&server, 0).await), "905441234567");
    assert_eq!(number(&body_of(&server, 1).await), "905321234567");
    assert!(matches!(
        client.deliver(Some("  "), IletimerkeziMessage::create("c")).await,
        Err(Error::Channel(ChannelError::MissingRecipient))
    ));
}

#[tokio::test]
async fn cancel_posts_the_order_id() {
    let server = MockServer::start().await;

    answer(&server, "/v1/cancel-order/json", status(json!("200"), "ok")).await;

    client(&server)
        .cancel("428")
        .await
        .unwrap_or_else(|error| panic!("cancel: {error}"));

    assert_eq!(body_of(&server, 0).await["request"]["order"], json!({ "id": "428" }));

    server.reset().await;
    answer(
        &server,
        "/v1/cancel-order/json",
        status(json!("455"), "Sipariş bulunamadı"),
    )
    .await;

    let error = client(&server).cancel("1").await.err();

    assert!(matches!(error, Some(Error::Api(ref api)) if api.message().contains("not found")));
}

#[tokio::test]
async fn balance_reads_amount_and_sms() {
    let server = MockServer::start().await;

    answer(
        &server,
        "/v1/get-balance/json",
        json!({ "response": {
            "status": { "code": 200, "message": "İşlem başarılı" },
            "balance": { "amount": "12.50", "sms": "18343" },
        } }),
    )
    .await;

    let balance = client(&server)
        .balance()
        .await
        .unwrap_or_else(|error| panic!("balance: {error}"));

    assert!((balance.amount - 12.5).abs() < f64::EPSILON);
    assert_eq!(balance.sms, 18343);
    assert_eq!(
        body_of(&server, 0).await,
        json!({ "request": { "authentication": { "key": "the-key", "hash": "the-hash" } } })
    );
}

#[tokio::test]
async fn senders_lists_the_approved_names() {
    let server = MockServer::start().await;

    answer(
        &server,
        "/v1/get-sender/json",
        json!({ "response": {
            "status": { "code": "200", "message": "ok" },
            "senders": { "sender": ["APITEST", "eMarka"] },
        } }),
    )
    .await;

    assert_eq!(
        client(&server)
            .senders()
            .await
            .unwrap_or_else(|error| panic!("senders: {error}")),
        ["APITEST", "eMarka"]
    );
}
