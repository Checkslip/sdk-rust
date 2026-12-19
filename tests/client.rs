//! Integration tests against a local mock server (wiremock).

use std::time::Duration;

use checkslip::time::macros::{date, datetime};
use checkslip::{
    ActorType, Client, CreateEndpoint, Error, EventType, ListDeliveriesParams, ListSlipsParams,
    LookupRequest, LotKind, Outcome, PartyKind, ReceiverKind, SlipData, ThresholdBasis,
    TimePrecision, UnavailableReason, UpdateEndpoint, UsageInterval, UsageParams,
};
use futures_util::TryStreamExt;
use serde_json::{json, Value};
use wiremock::matchers::{body_json, header, header_exists, method, path, query_param};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const KEY: &str = "csk_test_0123456789";

fn fixture(name: &str) -> Value {
    let raw = std::fs::read_to_string(format!(
        "{}/tests/fixtures/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    serde_json::from_str(&raw).unwrap()
}

fn client(server: &MockServer) -> Client {
    Client::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .retry_base_delay(Duration::from_millis(1))
        .build()
        .unwrap()
}

fn problem(status: u16, code: &str, title: &str) -> ResponseTemplate {
    ResponseTemplate::new(status)
        .insert_header("content-type", "application/problem+json")
        .insert_header("x-request-id", "0192d4e0-0000-7000-8000-00000000abcd")
        .set_body_json(json!({
            "type": format!("https://checkslip.com/problems/{}", code.to_lowercase().replace('_', "-")),
            "title": title,
            "status": status,
            "code": code,
            "instance": "/api/slips/lookup",
        }))
}

fn idem_keys(reqs: &[Request]) -> Vec<String> {
    reqs.iter()
        .map(|r| {
            r.headers
                .get("idempotency-key")
                .expect("idempotency-key header")
                .to_str()
                .unwrap()
                .to_owned()
        })
        .collect()
}

const QR: &str = "00330006000001010306902126302105340875102TH9104F86F";

#[tokio::test]
async fn lookup_qr_sends_auth_body_and_a_generated_key() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/slips/lookup"))
        .and(header("authorization", format!("Bearer {KEY}").as_str()))
        .and(header_exists("idempotency-key"))
        .and(body_json(
            json!({ "qr": QR, "client_reference": "order-1042" }),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("lookup_found")))
        .expect(1)
        .mount(&server)
        .await;

    let check = client(&server)
        .slips()
        .lookup(LookupRequest::qr(QR).client_reference("order-1042"))
        .await
        .unwrap();

    assert_eq!(check.outcome, Outcome::Found);
    let slip = check.slip.as_full().expect("full slip on FOUND");
    assert_eq!(slip.trans_ref, "630210534087");
    assert_eq!(slip.amount.satang, 5000);
    assert_eq!(
        slip.sender
            .bank
            .as_ref()
            .expect("a bank slip carries a sender bank")
            .code,
        "KKP"
    );
    assert_eq!(slip.sender.account.as_deref(), Some("0439"));
    // The masked number keeps the digits the bank shows in their real places,
    // so it can be shown without guessing the shape.
    assert_eq!(slip.sender.account_masked.as_deref(), Some("xxx-x-x0439-x"));
    assert_eq!(
        slip.receiver.account_masked.as_deref(),
        Some("xxx-x-xx968-1")
    );
    assert_eq!(slip.receiver.kind, ReceiverKind::BankAccount);
    assert_eq!(slip.transferred_at, datetime!(2026-10-29 10:33:30 +07:00));

    let reqs = server.received_requests().await.unwrap();
    let key = &idem_keys(&reqs)[0];
    assert!(checkslip::uuid::Uuid::parse_str(key).is_ok(), "{key}");
    let ua = reqs[0].headers.get("user-agent").unwrap().to_str().unwrap();
    assert!(ua.starts_with("checkslip-rust/"), "{ua}");
}

#[tokio::test]
async fn spec_examples_decode() {
    let bill: checkslip::SlipCheck =
        serde_json::from_value(fixture("lookup_found_bill_payment")).unwrap();
    let slip = bill.slip.as_full().unwrap();
    assert_eq!(slip.receiver.kind, ReceiverKind::BillPayment);
    assert!(slip.receiver.bank.is_none());
    assert_eq!(slip.amount.satang, 125050);

    let dup: checkslip::SlipCheck = serde_json::from_value(fixture("lookup_duplicate")).unwrap();
    assert_eq!(dup.outcome, Outcome::Duplicate);
    match &dup.slip {
        SlipData::Summary(s) => {
            assert_eq!(
                s.sender_bank
                    .as_ref()
                    .expect("a bank slip carries a sender bank")
                    .code,
                "KKP"
            );
            assert_eq!(s.receiver_bank.as_ref().unwrap().code, "GSB");
        }
        other => panic!("expected summary, got {other:?}"),
    }
    // The code reaches the caller, which is the point of carrying it: it is
    // what a customer shows a person and what they can type back to open the
    // lookup, in place of the request_id.
    assert_eq!(dup.code, "CHK-9B1DM-5PXC4");
    let first = dup.duplicate_of.unwrap();
    assert_eq!(
        first.request_id.to_string(),
        "0192d4e0-7c1a-7b3e-9f00-1a2b3c4d5e6f"
    );
    // And the code of the first lookup is absent from this fixture, which is
    // the shape the document describes: it is null once that lookup is past
    // your history. Without `serde(default)` the whole answer would fail to
    // decode here rather than hand back `None` (checkslip/verify
    // h-mx6b9lb0983e41 confirmed only this one is nullable).
    assert_eq!(first.code, None);
}

#[tokio::test]
async fn caller_key_is_sent_unchanged() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/slips/lookup"))
        .and(header("idempotency-key", "order-1042-slip-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("lookup_found")))
        .expect(1)
        .mount(&server)
        .await;
    client(&server)
        .slips()
        .lookup(LookupRequest::qr(QR).idempotency_key("order-1042-slip-1"))
        .await
        .unwrap();
}

#[tokio::test]
async fn lookup_retries_5xx_with_the_same_key() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/slips/lookup"))
        .respond_with(problem(503, "UNAVAILABLE", "ธนาคารไม่ตอบ"))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/slips/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("lookup_found")))
        .mount(&server)
        .await;

    let check = client(&server)
        .slips()
        .lookup(LookupRequest::qr(QR))
        .await
        .unwrap();
    assert_eq!(check.outcome, Outcome::Found);

    let keys = idem_keys(&server.received_requests().await.unwrap());
    assert_eq!(keys.len(), 2);
    assert_eq!(keys[0], keys[1], "retry must reuse the key");
}

#[tokio::test]
async fn lookup_retries_idempotency_in_flight() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(problem(409, "IDEMPOTENCY_IN_FLIGHT", "กำลังทำงาน"))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("lookup_found")))
        .mount(&server)
        .await;
    client(&server)
        .slips()
        .lookup(LookupRequest::qr(QR))
        .await
        .unwrap();
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

#[tokio::test]
async fn rate_limit_waits_for_retry_after_then_succeeds() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/billing/balance"))
        .respond_with(
            problem(429, "RATE_LIMITED", "เรียกถี่เกินเพดาน").insert_header("retry-after", "1"),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/billing/balance"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "account_id": "6f1c2a8e-2b4f-4d6a-9a52-3a1f0c8e9b10",
            "credits": 120,
            "low": false,
            "threshold": 10,
            "expires_at": "2027-11-01T00:00:00+07:00",
            "updated_at": "2026-11-09T09:00:00+07:00",
            "last_entry_id": null
        })))
        .mount(&server)
        .await;

    let started = std::time::Instant::now();
    let bal = client(&server).billing().balance().get().await.unwrap();
    assert!(
        started.elapsed() >= Duration::from_millis(950),
        "waited Retry-After"
    );
    assert_eq!(bal.credits, 120);
    // The live answer carries no threshold_basis, and has not since billing
    // 0.48.0 (9 Nov 2026). While the field was required here, this call failed
    // with Error::Decode for every customer.
    assert_eq!(bal.threshold_basis, None);
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

#[tokio::test]
async fn rate_limit_error_after_retries_run_out() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            problem(429, "RATE_LIMITED", "เรียกถี่เกินเพดาน").insert_header("retry-after", "7"),
        )
        .mount(&server)
        .await;
    let c = Client::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .max_retries(0)
        .build()
        .unwrap();
    let err = c.billing().balance().get().await.unwrap_err();
    match err {
        Error::RateLimited {
            retry_after,
            request_id,
        } => {
            assert_eq!(retry_after, Some(Duration::from_secs(7)));
            assert_eq!(
                request_id.as_deref(),
                Some("0192d4e0-0000-7000-8000-00000000abcd")
            );
        }
        other => panic!("expected RateLimited, got {other:?}"),
    }
}

#[tokio::test]
async fn long_retry_after_is_not_waited_out() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(problem(429, "RATE_LIMITED", "x").insert_header("retry-after", "3600"))
        .mount(&server)
        .await;
    let err = client(&server).billing().balance().get().await.unwrap_err();
    assert!(matches!(err, Error::RateLimited { .. }));
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn post_without_key_is_not_retried_on_5xx() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/webhooks/endpoints"))
        .respond_with(problem(500, "INTERNAL", "ระบบขัดข้อง"))
        .mount(&server)
        .await;
    let err = client(&server)
        .webhooks()
        .endpoints()
        .create(&CreateEndpoint::new(
            "https://shop.example/hooks/checkslip",
            [EventType::SlipChecked],
        ))
        .await
        .unwrap_err();
    assert_eq!(err.status(), Some(500));
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn get_is_retried_on_5xx_up_to_max_retries() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(problem(502, "INTERNAL", "bad gateway"))
        .mount(&server)
        .await;
    let err = client(&server).billing().balance().get().await.unwrap_err();
    assert_eq!(err.status(), Some(502));
    assert_eq!(
        server.received_requests().await.unwrap().len(),
        1 + checkslip::DEFAULT_MAX_RETRIES as usize
    );
}

#[tokio::test]
async fn problem_json_becomes_api_error() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(problem(402, "NO_CREDIT", "เครดิตไม่พอ"))
        .mount(&server)
        .await;
    let err = client(&server)
        .slips()
        .lookup(LookupRequest::qr(QR))
        .await
        .unwrap_err();
    assert_eq!(err.code(), Some("NO_CREDIT"));
    assert_eq!(
        err.request_id(),
        Some("0192d4e0-0000-7000-8000-00000000abcd")
    );
    match err {
        Error::Api {
            status,
            code,
            title,
            problem,
            ..
        } => {
            assert_eq!(status, 402);
            assert_eq!(code, "NO_CREDIT");
            assert_eq!(title, "เครดิตไม่พอ");
            assert_eq!(
                problem.type_uri.as_deref(),
                Some("https://checkslip.com/problems/no-credit")
            );
        }
        other => panic!("expected Api, got {other:?}"),
    }
    // 4xx is never retried
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn non_json_error_body_still_gives_status() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(404).set_body_string("<html>nope</html>"))
        .mount(&server)
        .await;
    let err = client(&server)
        .slips()
        .get(checkslip::uuid::Uuid::nil())
        .await
        .unwrap_err();
    match err {
        Error::Api {
            status,
            code,
            title,
            ..
        } => {
            assert_eq!(status, 404);
            assert_eq!(code, "");
            assert_eq!(title, "Not Found");
        }
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn bad_success_body_is_a_decode_error() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-request-id", "r-1")
                .set_body_json(json!({ "credits": "lots" })),
        )
        .mount(&server)
        .await;
    let err = client(&server).billing().balance().get().await.unwrap_err();
    assert!(matches!(err, Error::Decode { .. }), "{err:?}");
    assert_eq!(err.request_id(), Some("r-1"));
}

fn record(id_suffix: u32, outcome: &str) -> Value {
    json!({
        "request_id": format!("0192d4e0-7c1a-7b3e-9f00-{id_suffix:012}"),
        // Every record carries the same code, which a real page would not do,
        // because no test here reads it and the last character of a code is a
        // check: a code made up per row would be an invalid value sitting in a
        // test whose job is to prove decoding. This one is the document's own
        // `found` example.
        "code": "CHK-7K3M9-QX2HW",
        "outcome": outcome,
        "checked_at": "2026-10-29T10:41:02+07:00",
        "channel": "API",
        "api_key_id": "AbCdEf123456",
        "status": 200,
        "latency_ms": 812,
        "checked_elsewhere": false,
        "charged": true,
        "charge_confirmed": true,
        "free_reason": null,
    })
}

#[tokio::test]
async fn list_all_follows_next_cursor() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/slips"))
        .and(query_param("cursor", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [record(3, "FOUND")],
            "next_cursor": "p3"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/slips"))
        .and(query_param("cursor", "p3"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [record(4, "SOMETHING_NEW")],
            "next_cursor": null
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/slips"))
        .and(query_param("outcome", "FOUND"))
        .and(query_param("limit", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [record(1, "FOUND"), record(2, "NOT_FOUND")],
            "next_cursor": "p2"
        })))
        .with_priority(10)
        .mount(&server)
        .await;

    let all: Vec<_> = client(&server)
        .slips()
        .list_all(ListSlipsParams::new().outcome([Outcome::Found]).limit(2))
        .try_collect()
        .await
        .unwrap();

    assert_eq!(all.len(), 4);
    assert_eq!(all[1].outcome, Outcome::NotFound);
    assert_eq!(all[3].outcome, Outcome::Unknown("SOMETHING_NEW".into()));
    assert_eq!(all[0].charged, Some(true));

    let reqs = server.received_requests().await.unwrap();
    assert_eq!(reqs.len(), 3);
    // every page keeps the filters
    for r in &reqs {
        let q = r.url.query().unwrap_or("");
        assert!(q.contains("outcome=FOUND") && q.contains("limit=2"), "{q}");
    }
}

#[tokio::test]
async fn image_lookup_sends_multipart() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/slips/lookup"))
        .and(header_exists("idempotency-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("lookup_found")))
        .mount(&server)
        .await;

    let png = b"\x89PNG\r\n\x1a\nfake image bytes".to_vec();
    client(&server)
        .slips()
        .lookup(LookupRequest::image(png).client_reference("order-7"))
        .await
        .unwrap();

    let reqs = server.received_requests().await.unwrap();
    let ct = reqs[0]
        .headers
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(ct.starts_with("multipart/form-data; boundary="), "{ct}");
    let body = String::from_utf8_lossy(&reqs[0].body);
    assert!(
        body.contains("name=\"image\"; filename=\"slip.png\""),
        "{body}"
    );
    assert!(body.contains("Content-Type: image/png"), "{body}");
    assert!(body.contains("fake image bytes"));
    assert!(body.contains("name=\"client_reference\""));
    assert!(body.contains("order-7"));
}

#[tokio::test]
async fn image_lookup_retry_resends_the_whole_image() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(problem(500, "INTERNAL", "x"))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("lookup_found")))
        .mount(&server)
        .await;
    let jpeg = [&[0xFFu8, 0xD8, 0xFF, 0xE0][..], b"jpeg payload"].concat();
    client(&server)
        .slips()
        .lookup(LookupRequest::image(jpeg))
        .await
        .unwrap();
    let reqs = server.received_requests().await.unwrap();
    assert_eq!(reqs.len(), 2);
    for r in &reqs {
        assert!(String::from_utf8_lossy(&r.body).contains("jpeg payload"));
    }
    let keys = idem_keys(&reqs);
    assert_eq!(keys[0], keys[1]);
}

#[tokio::test]
async fn endpoint_create_and_patch() {
    let server = MockServer::start().await;
    let endpoint = json!({
        "id": "ep_01JC0000000000000000000000",
        "url": "https://shop.example/hooks/checkslip",
        "description": null,
        "event_types": ["slip.checked"],
        "enabled": true,
        "disabled_reason": null,
        "secret_hint": "…AKI=",
        "created_at": "2026-11-09T10:00:00+07:00",
        "updated_at": "2026-11-09T10:00:00+07:00"
    });
    let mut with_secret = endpoint.clone();
    with_secret["secret"] = json!("whsec_MfKQ9r8GKYqrTwjUPD8ILPZIo2LaLaSw8xU3ajqMAKI=");
    Mock::given(method("POST"))
        .and(path("/api/webhooks/endpoints"))
        .and(body_json(json!({
            "url": "https://shop.example/hooks/checkslip",
            "event_types": ["slip.checked"]
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(with_secret))
        .mount(&server)
        .await;
    let mut disabled = endpoint.clone();
    disabled["enabled"] = json!(false);
    disabled["disabled_reason"] = json!("MANUAL");
    Mock::given(method("PATCH"))
        .and(path(
            "/api/webhooks/endpoints/ep_01JC0000000000000000000000",
        ))
        .and(header("content-type", "application/merge-patch+json"))
        .and(body_json(json!({ "enabled": false })))
        .respond_with(ResponseTemplate::new(200).set_body_json(disabled))
        .mount(&server)
        .await;

    let c = client(&server);
    let created = c
        .webhooks()
        .endpoints()
        .create(&CreateEndpoint::new(
            "https://shop.example/hooks/checkslip",
            [EventType::SlipChecked],
        ))
        .await
        .unwrap();
    assert!(created.secret.expose().starts_with("whsec_"));
    assert!(
        !format!("{created:?}").contains("MfKQ"),
        "Debug must hide the secret"
    );

    let updated = c
        .webhooks()
        .endpoints()
        .update(&created.endpoint.id, &UpdateEndpoint::new().enabled(false))
        .await
        .unwrap();
    assert!(!updated.enabled);
    assert_eq!(
        updated.disabled_reason,
        Some(checkslip::DisabledReason::Manual)
    );
}

#[tokio::test]
async fn keyed_webhook_posts_get_a_key() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(
            "/api/webhooks/deliveries/dlv_01JC0000000000000000000000/redeliver",
        ))
        .and(header("idempotency-key", "redo-1"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "id": "dlv_01JC0000000000000000000000",
            "message_id": "msg_01JC0000000000000000000000",
            "endpoint_id": "ep_01JC0000000000000000000000",
            "request_id": "0192d4e0-7c1a-7b3e-9f00-1a2b3c4d5e6f",
            "event_type": "slip.checked",
            "status": "PENDING",
            "attempt_count": 0,
            "next_attempt_at": "2026-11-09T10:00:05+07:00",
            "last_attempt_at": null,
            "last_http_status": null,
            "created_at": "2026-11-09T10:00:00+07:00"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(
            "/api/webhooks/endpoints/ep_01JC0000000000000000000000/secret/rotate",
        ))
        .and(header_exists("idempotency-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "secret": "whsec_MfKQ9r8GKYqrTwjUPD8ILPZIo2LaLaSw8xU3ajqMAKI=",
            "previous_secret_expires_at": "2026-11-10T10:00:00+07:00"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let c = client(&server);
    let d = c
        .webhooks()
        .deliveries()
        .redeliver("dlv_01JC0000000000000000000000", Some("redo-1"))
        .await
        .unwrap();
    assert_eq!(d.status, checkslip::DeliveryStatus::Pending);
    // The lookup this message carries, for GET /api/slips/{request_id}.
    assert_eq!(
        d.request_id.map(|id| id.to_string()).as_deref(),
        Some("0192d4e0-7c1a-7b3e-9f00-1a2b3c4d5e6f")
    );
    c.webhooks()
        .endpoints()
        .rotate_secret("ep_01JC0000000000000000000000", None)
        .await
        .unwrap();
}

#[tokio::test]
async fn banks_need_no_key_and_usage_sends_dates() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/banks"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [{
                "code": "KBANK", "bot_code": "004",
                "name_th": "ธนาคารกสิกรไทย", "name_en": "Kasikornbank",
                "supported_since": "2026-10-01", "landing_page": true, "lookback_days": 90
            }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/usage"))
        .and(query_param("from", "2026-11-01"))
        .and(query_param("to", "2026-11-09"))
        .and(query_param("interval", "DAY"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "interval": "DAY",
            "from": "2026-11-01",
            "to": "2026-11-09",
            "timezone": "Asia/Bangkok",
            "as_of": "2026-11-09T10:00:00+07:00",
            "buckets": [{
                "start": "2026-11-01",
                "checks": 3, "charged": 2, "free_not_found": 1, "free_duplicate": 0,
                "free_unavailable": 0, "free_invalid_qr": 0, "free_invalid_file": 0,
                "free_qr_tampered": 0, "free_too_old": 0, "free_no_credit": 0,
                "free_hold_expired": 0, "free_system_error": 0
            }],
            "totals": {
                "checks": 3, "charged": 2, "free_not_found": 1, "free_duplicate": 0,
                "free_unavailable": 0, "free_invalid_qr": 0, "free_invalid_file": 0,
                "free_qr_tampered": 0, "free_too_old": 0, "free_no_credit": 0,
                "free_hold_expired": 0, "free_system_error": 0
            }
        })))
        .mount(&server)
        .await;

    let anon = Client::builder().base_url(server.uri()).build().unwrap();
    let banks = anon.banks().list().await.unwrap();
    assert_eq!(banks[0].code, "KBANK");
    assert_eq!(banks[0].supported_since, date!(2026 - 10 - 01));

    let usage = client(&server)
        .usage()
        .get(
            &UsageParams::new(date!(2026 - 11 - 01), date!(2026 - 11 - 09))
                .interval(UsageInterval::Day),
        )
        .await
        .unwrap();
    assert_eq!(usage.totals.charged, 2);
    assert_eq!(usage.buckets[0].counts.free_not_found, 1);

    let reqs = server.received_requests().await.unwrap();
    assert!(reqs[0].headers.get("authorization").is_none());
    assert!(reqs[1].headers.get("authorization").is_some());
}

#[tokio::test]
async fn network_errors_retry_on_get_then_surface() {
    // Bind and drop a listener so the port is very likely closed.
    let port = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let c = Client::builder()
        .api_key(KEY)
        .base_url(format!("http://127.0.0.1:{port}"))
        .retry_base_delay(Duration::from_millis(1))
        .build()
        .unwrap();
    let err = c.billing().balance().get().await.unwrap_err();
    assert!(matches!(err, Error::Http(_)), "{err:?}");
}

/// A 503 UNAVAILABLE as the API sends it, with or without a reason
/// (verify contract 0.80.2). Retry-After is 0 so the test does not sit out
/// the real 60 seconds.
fn unavailable(reason: Option<&str>) -> ResponseTemplate {
    let mut body = json!({
        "type": "https://checkslip.com/problems/unavailable",
        "title": "ติดต่อไม่ได้",
        "status": 503,
        "code": "UNAVAILABLE",
        "instance": "/api/slips/lookup",
    });
    if let Some(reason) = reason {
        body["reason"] = json!(reason);
    }
    ResponseTemplate::new(503)
        .insert_header("content-type", "application/problem+json")
        .insert_header("retry-after", "0")
        .set_body_json(body)
}

fn no_retry_client(server: &MockServer) -> Client {
    Client::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .max_retries(0)
        .build()
        .unwrap()
}

#[tokio::test]
async fn unavailable_carries_its_reason() {
    for (sent, want) in [
        ("NOT_SEEN", UnavailableReason::NotSeen),
        ("SOURCE_DOWN", UnavailableReason::SourceDown),
        // A reason added to the API after this version of the crate keeps the
        // word the server sent, so the caller can log it and fall back.
        (
            "BANK_REFUSED_US",
            UnavailableReason::Unknown("BANK_REFUSED_US".to_owned()),
        ),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(unavailable(Some(sent)))
            .mount(&server)
            .await;

        let err = no_retry_client(&server)
            .slips()
            .lookup(LookupRequest::qr(QR))
            .await
            .unwrap_err();

        assert_eq!(err.code(), Some("UNAVAILABLE"));
        assert_eq!(err.unavailable_reason(), Some(&want), "sent {sent}");
        assert_eq!(want.as_str(), sent);
        match err {
            Error::Api { problem, .. } => assert_eq!(problem.reason.as_ref(), Some(&want)),
            other => panic!("expected Api, got {other:?}"),
        }
    }
}

#[tokio::test]
async fn unavailable_without_a_reason_reads_as_none() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(unavailable(None))
        .mount(&server)
        .await;

    let err = no_retry_client(&server)
        .slips()
        .lookup(LookupRequest::qr(QR))
        .await
        .unwrap_err();

    assert_eq!(err.code(), Some("UNAVAILABLE"));
    // Our own failure sends no reason: the caller handles it like SOURCE_DOWN.
    assert_eq!(err.unavailable_reason(), None);
}

#[tokio::test]
async fn only_a_503_reports_a_reason() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(422)
                .insert_header("content-type", "application/problem+json")
                .set_body_json(json!({
                    "type": "https://checkslip.com/problems/invalid-qr",
                    "title": "QR ไม่ใช่สลิป",
                    "status": 422,
                    "code": "INVALID_QR",
                    "instance": "/api/slips/lookup",
                    "reason": "NOT_SEEN",
                })),
        )
        .mount(&server)
        .await;

    let err = no_retry_client(&server)
        .slips()
        .lookup(LookupRequest::qr(QR))
        .await
        .unwrap_err();

    assert_eq!(err.code(), Some("INVALID_QR"));
    assert_eq!(err.unavailable_reason(), None);
}

/// The field is optional now, not gone: a body that still carries it reads
/// through, so an older server or a replayed fixture does not fail the call.
#[tokio::test]
async fn balance_still_reads_a_threshold_basis_when_one_arrives() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/billing/balance"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "account_id": "6f1c2a8e-2b4f-4d6a-9a52-3a1f0c8e9b10",
            "credits": 7,
            "low": true,
            "threshold": 10,
            "threshold_basis": "AVG_7_DAYS",
            "expires_at": null,
            "updated_at": "2026-11-20T09:00:00+07:00",
            "last_entry_id": null
        })))
        .mount(&server)
        .await;

    let bal = no_retry_client(&server)
        .billing()
        .balance()
        .get()
        .await
        .unwrap();
    assert_eq!(bal.threshold_basis, Some(ThresholdBasis::Avg7Days));
}

/// A 5xx that asks for longer than `max_retry_after` is returned at once. The
/// client used to fall back to its own backoff here, which asks again sooner
/// than the server allowed; js and go have always answered at once (pm
/// h-mwp275vt5f7).
#[tokio::test]
async fn a_retry_after_over_the_ceiling_is_not_retried() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/billing/balance"))
        .respond_with(
            ResponseTemplate::new(503)
                .insert_header("content-type", "application/problem+json")
                .insert_header("retry-after", "3600")
                .set_body_json(json!({
                    "type": "https://checkslip.com/problems/credit-unavailable",
                    "title": "ระบบเครดิตไม่พร้อม",
                    "status": 503,
                    "code": "CREDIT_UNAVAILABLE",
                    "instance": "/api/billing/balance",
                })),
        )
        .mount(&server)
        .await;

    let started = std::time::Instant::now();
    let err = client(&server).billing().balance().get().await.unwrap_err();

    assert_eq!(err.status(), Some(503));
    assert_eq!(err.code(), Some("CREDIT_UNAVAILABLE"));
    assert_eq!(
        server.received_requests().await.unwrap().len(),
        1,
        "asked again although the server said to wait an hour"
    );
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "waited instead of answering"
    );
}

/// The ceiling only stops a wait that is too long: a Retry-After inside it is
/// still waited out and the call retried.
#[tokio::test]
async fn a_retry_after_inside_the_ceiling_is_still_retried() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/billing/balance"))
        .respond_with(
            ResponseTemplate::new(503)
                .insert_header("content-type", "application/problem+json")
                .insert_header("retry-after", "0")
                .set_body_json(json!({
                    "type": "https://checkslip.com/problems/credit-unavailable",
                    "title": "ระบบเครดิตไม่พร้อม",
                    "status": 503,
                    "code": "CREDIT_UNAVAILABLE",
                    "instance": "/api/billing/balance",
                })),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/billing/balance"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "account_id": "6f1c2a8e-2b4f-4d6a-9a52-3a1f0c8e9b10",
            "credits": 5,
            "low": true,
            "threshold": 10,
            "expires_at": null,
            "updated_at": "2026-11-20T09:00:00+07:00",
            "last_entry_id": null
        })))
        .mount(&server)
        .await;

    let bal = client(&server).billing().balance().get().await.unwrap();
    assert_eq!(bal.credits, 5);
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

/// A READY evidence export, with the manifest exactly as the published API
/// reference describes it: format, record_count, sha256, size_bytes. This crate
/// demanded two fields the API has never sent (`hash_algorithm`,
/// `canonicalization`), so every READY export failed to decode.
#[tokio::test]
async fn a_ready_evidence_export_decodes() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(
            "/api/audit/exports/0192d4e0-0000-7000-8000-00000000f00d",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "export_id": "0192d4e0-0000-7000-8000-00000000f00d",
            "status": "READY",
            "from_day": "2026-11-01",
            "to_day": "2026-11-07",
            "streams": ["INBOUND"],
            "created_at": "2026-11-08T09:00:00+07:00",
            "ready_at": "2026-11-08T09:03:00+07:00",
            "expires_at": "2026-12-08T09:03:00+07:00",
            "manifest": {
                "format": "checkslip-audit-export/3",
                "record_count": 1402,
                "sha256": "3b1f2c4d5e6a7b8c9d0e1f2a3b4c5d6e7f8091a2b3c4d5e6f708192a3b4c5d6e",
                "size_bytes": 884215
            }
        })))
        .mount(&server)
        .await;

    let export = no_retry_client(&server)
        .audit()
        .exports()
        .get(checkslip::uuid::Uuid::parse_str("0192d4e0-0000-7000-8000-00000000f00d").unwrap())
        .await
        .unwrap();

    let manifest = export.manifest.expect("a READY export carries a manifest");
    assert_eq!(manifest.record_count, 1402);
    assert_eq!(manifest.format, "checkslip-audit-export/3");
    assert_eq!(manifest.size_bytes, 884215);
}

/// The credit lots behind a balance (billing contract 0.72.1): the campaign lot
/// is charged first because it expires first, and `credits` is their sum.
#[tokio::test]
async fn a_balance_carries_its_lots() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/billing/balance"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "account_id": "6f1c2a8e-2b4f-4d6a-9a52-3a1f0c8e9b10",
            "credits": 1250,
            "low": false,
            "threshold": 40,
            "credits_per_year": 1800,
            "expires_at": "2027-10-29T00:00:00+07:00",
            "updated_at": "2026-11-20T09:00:00+07:00",
            "last_entry_id": null,
            "next_expires_at": "2027-02-01T00:00:00+07:00",
            "lots": [
                {
                    "id": "0192d4e0-0000-7000-8000-0000000000a1",
                    "kind": "CAMPAIGN",
                    "campaign_id": "0192d4e0-0000-7000-8000-0000000000c1",
                    "campaign_name": { "th": "โปรเปิดตัว", "en": "Launch offer" },
                    "credits_left": 250,
                    "granted": 500,
                    "expires_at": "2027-02-01T00:00:00+07:00",
                    "usable": true,
                    "usable_today": 20
                },
                {
                    "id": "0192d4e0-0000-7000-8000-0000000000a2",
                    "kind": "PAID",
                    "campaign_id": null,
                    "campaign_name": null,
                    "credits_left": 1000,
                    "granted": null,
                    "expires_at": "2027-10-29T00:00:00+07:00",
                    "usable": true,
                    "usable_today": null
                }
            ]
        })))
        .mount(&server)
        .await;

    let bal = no_retry_client(&server)
        .billing()
        .balance()
        .get()
        .await
        .unwrap();

    assert_eq!(bal.credits_per_year, Some(1800));
    assert_eq!(bal.lots.len(), 2);
    let campaign = &bal.lots[0];
    assert_eq!(campaign.kind, LotKind::Campaign);
    assert_eq!(campaign.credits_left, 250);
    assert_eq!(campaign.granted, Some(500));
    assert_eq!(campaign.usable_today, Some(20));
    assert!(campaign.usable);
    let name = campaign
        .campaign_name
        .as_ref()
        .expect("a campaign lot carries the campaign name");
    assert_eq!(name.en, "Launch offer");
    assert_eq!(name.th, "โปรเปิดตัว");

    // The paid lot has no campaign and no daily number, and None is not 0: a
    // reader can tell "no limit" from "nothing left today".
    let paid = &bal.lots[1];
    assert_eq!(paid.kind, LotKind::Paid);
    assert_eq!(paid.campaign_id, None);
    assert_eq!(paid.campaign_name, None);
    assert_eq!(paid.granted, None);
    assert_eq!(paid.usable_today, None);
    assert_eq!(bal.credits, campaign.credits_left + paid.credits_left);
    assert_eq!(bal.next_expires_at, Some(campaign.expires_at));
}

/// An unknown lot kind keeps the word the server sent, so a reader can still
/// show the credits and their expiry.
#[tokio::test]
async fn an_unknown_lot_kind_is_kept() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/billing/balance"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "account_id": "6f1c2a8e-2b4f-4d6a-9a52-3a1f0c8e9b10",
            "credits": 5,
            "low": true,
            "threshold": 10,
            "expires_at": null,
            "updated_at": "2026-11-20T09:00:00+07:00",
            "lots": [{
                "id": "0192d4e0-0000-7000-8000-0000000000a3",
                "kind": "PARTNER_GIFT",
                "credits_left": 5,
                "expires_at": "2027-03-01T00:00:00+07:00",
                "usable": true
            }]
        })))
        .mount(&server)
        .await;

    let bal = no_retry_client(&server)
        .billing()
        .balance()
        .get()
        .await
        .unwrap();

    assert_eq!(
        bal.lots[0].kind,
        LotKind::Unknown("PARTNER_GIFT".to_owned())
    );
    assert_eq!(bal.lots[0].credits_left, 5);
}

/// A test message has no lookup behind it, so request_id is null and the field
/// reads as None: the doc comment tells the reader not to call GET with it, and
/// None is what makes that checkable (checkslip/webhook h-mwp6pbmg810).
#[tokio::test]
async fn a_test_message_carries_no_lookup_id() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/webhooks/deliveries"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [{
                "id": "dlv_01JC0000000000000000000001",
                "message_id": "msg_01JC0000000000000000000001",
                "request_id": null,
                "endpoint_id": "ep_01JC0000000000000000000000",
                "event_type": "webhook.test",
                "status": "PENDING",
                "attempt_count": 0,
                "next_attempt_at": null,
                "last_attempt_at": null,
                "last_http_status": null,
                "created_at": "2026-11-09T10:00:00+07:00"
            }],
            "next_cursor": null
        })))
        .mount(&server)
        .await;

    let page = no_retry_client(&server)
        .webhooks()
        .deliveries()
        .list(&ListDeliveriesParams::default())
        .await
        .unwrap();

    assert_eq!(page.items[0].request_id, None);
}

/// An API request record as the published reference describes it: latency_ms is
/// required and this crate had no field for it, so a caller could not read how
/// long a request took. The record also carries no redactions and an audit
/// event no causation_id; both left the customer API, and this crate was the
/// only one of the four still declaring them.
#[tokio::test]
async fn an_api_request_record_reads_its_latency() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(
            "/api/audit/requests/0192d4e0-7c1a-7b3e-9f00-1a2b3c4d5e6f",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "request_id": "0192d4e0-7c1a-7b3e-9f00-1a2b3c4d5e6f",
            "received_at": "2026-11-20T09:00:00+07:00",
            "channel": "API",
            "method": "POST",
            "route": "/api/slips/lookup",
            "http_status": 200,
            "latency_ms": 812,
            "api_key_id": "key_01JC0000000000000000000000",
            "outcome_code": "FOUND"
        })))
        .mount(&server)
        .await;

    let record = no_retry_client(&server)
        .audit()
        .requests()
        .get(checkslip::uuid::Uuid::parse_str("0192d4e0-7c1a-7b3e-9f00-1a2b3c4d5e6f").unwrap())
        .await
        .unwrap();

    assert_eq!(record.latency_ms, 812);
    assert_eq!(record.http_status, 200);
}

/// An audit event's actor carries no assurance. Customer routes answer from an
/// allow-list and never return `actor.assurance`, so the field could only ever
/// read `None`; this crate was the last of the four still declaring it, the
/// same way it was last with redactions and causation_id.
///
/// The payload here sends assurance anyway, which is the case that matters: a
/// field this crate does not declare has to be ignored rather than refuse the
/// whole answer. The second assertion is the guard against the field coming
/// back -- it serialises to `"assurance": null` the moment it is declared
/// again, because nothing skips it.
#[tokio::test]
async fn an_audit_event_actor_carries_no_assurance() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(
            "/api/audit/events/0192d4e0-7c1a-7b3e-9f00-1a2b3c4d5e70",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "event_id": "0192d4e0-7c1a-7b3e-9f00-1a2b3c4d5e70",
            "category": "ACCESS",
            "outcome": "SUCCESS",
            "occurred_at": "2026-11-20T09:00:00+07:00",
            "actor": {
                "type": "USER",
                "id": "0192d4e0-7c1a-7b3e-9f00-1a2b3c4d5e71",
                "assurance": "MFA"
            },
            "channel": "API",
            "action": "api_key.created",
            "target": { "type": "api_key", "id": "key_01JC0000000000000000000000" }
        })))
        .mount(&server)
        .await;

    let event = no_retry_client(&server)
        .audit()
        .events()
        .get(checkslip::uuid::Uuid::parse_str("0192d4e0-7c1a-7b3e-9f00-1a2b3c4d5e70").unwrap())
        .await
        .unwrap();

    assert_eq!(event.actor.actor_type, ActorType::User);

    let actor = serde_json::to_value(&event.actor).unwrap();
    assert!(
        actor.get("assurance").is_none(),
        "the actor must carry no assurance, got {actor}"
    );
}

/// A wallet transfer carries no bank: `kind` is `WALLET`, `bank` is `None` and
/// `wallet` is set. Before this was handled the whole answer failed to decode.
#[tokio::test]
async fn wallet_slip_decodes_without_a_bank() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/slips/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("lookup_found_wallet")))
        .mount(&server)
        .await;

    let check = client(&server)
        .slips()
        .lookup(LookupRequest::qr(QR))
        .await
        .unwrap();

    let slip = check.slip.as_full().expect("full slip on FOUND");
    let sender = &slip.sender;
    assert_eq!(sender.kind, PartyKind::Wallet);
    assert!(sender.bank.is_none(), "a wallet has no bank");
    assert_eq!(
        sender
            .wallet
            .as_ref()
            .expect("a wallet slip carries a wallet")
            .code,
        "TRUEMONEY"
    );
    // The wallet's phone number is the one masked field it has.
    assert_eq!(sender.account_masked.as_deref(), Some("087-xxx-7711"));
    assert_eq!(slip.sender_note.as_deref(), Some("ค่าอาหาร"));
    assert_eq!(slip.transferred_at_precision, Some(TimePrecision::Minute));
}

/// The document's own `found_wallet` example, byte for byte: a wallet sent to a
/// wallet, so the *receiver* carries `kind` `WALLET` with no bank either. The
/// contract added `WALLET` to `ReceiverKind` in the same release, and this is
/// the shape that reaches a customer who receives into TrueMoney.
#[tokio::test]
async fn a_wallet_receiver_decodes_without_a_bank() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/slips/lookup"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(fixture("lookup_found_wallet_to_wallet")),
        )
        .mount(&server)
        .await;

    let check = client(&server)
        .slips()
        .lookup(LookupRequest::qr(QR))
        .await
        .unwrap();

    let slip = check.slip.as_full().expect("full slip on FOUND");
    let receiver = &slip.receiver;
    assert_eq!(receiver.kind, ReceiverKind::Wallet);
    assert!(receiver.bank.is_none(), "a wallet receiver has no bank");
    assert_eq!(
        receiver
            .wallet
            .as_ref()
            .expect("a wallet receiver carries a wallet")
            .code,
        "TRUEMONEY"
    );
    assert_eq!(receiver.account_masked.as_deref(), Some("097-xxx-9754"));
    // Both sides are wallets here, so neither carries a name.
    assert!(receiver.name_th.is_none() && receiver.name_en.is_none());
}

/// The history row of a wallet lookup: the summary's `sender_bank` is `None`.
/// This is reachable before any wallet lookup succeeds, so it decodes on its own.
#[tokio::test]
async fn wallet_summary_decodes_without_a_sender_bank() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/slips/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("lookup_duplicate_wallet")))
        .mount(&server)
        .await;

    let check = client(&server)
        .slips()
        .lookup(LookupRequest::qr(QR))
        .await
        .unwrap();

    match &check.slip {
        SlipData::Summary(s) => {
            assert_eq!(s.kind, PartyKind::Wallet);
            assert!(
                s.sender_bank.is_none(),
                "a wallet summary has no sender bank"
            );
            assert_eq!(
                s.sender_wallet
                    .as_ref()
                    .expect("a wallet summary carries a wallet")
                    .code,
                "TRUEMONEY"
            );
        }
        other => panic!("expected summary, got {other:?}"),
    }
}

/// An answer from before these fields existed must still decode, for the fields
/// that are still optional here.
///
/// `kind` left this test when it stopped being `Option`: every answer carries
/// it now, so an answer without it does not decode at all rather than decoding
/// to `None`. That is the point of the tightening, and the fixtures grew the
/// field for it. The others stay optional and stay asserted here.
#[tokio::test]
async fn an_answer_without_the_wallet_fields_still_decodes() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/slips/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("lookup_found")))
        .mount(&server)
        .await;

    let check = client(&server)
        .slips()
        .lookup(LookupRequest::qr(QR))
        .await
        .unwrap();

    let slip = check.slip.as_full().expect("full slip on FOUND");
    assert!(slip.sender.wallet.is_none());
    assert_eq!(slip.sender_note, None);
    assert_eq!(slip.transferred_at_precision, None);
    assert!(slip.sender.bank.is_some(), "a bank slip still has its bank");
}
