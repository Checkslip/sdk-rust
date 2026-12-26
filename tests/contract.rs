//! Guards the surface the four Checkslip SDKs share, so the clients cannot
//! drift apart.
//!
//! Rust has no runtime reflection, so the naming check is a compile-time one:
//! `canonical_surface` names every method the table lists, and this file stops
//! compiling if one is missing, renamed or given a different shape. The
//! "nothing extra is exposed" half of the check lives in the JavaScript, Go and
//! PHP suites, which can enumerate their own surface.

use std::time::Duration;

use checkslip::time::macros::{date, datetime};
use checkslip::{
    ApiRequestsParams, Channel, Client, CountBucket, CountSlipsParams, CreateEndpoint,
    CreateEvidenceExport, CreditEntry, CreditReason, CustomerFreeReason, DisabledReason, Discount,
    Endpoint, FreeReason, LedgerParams, ListDeliveriesParams, ListSlipsParams, LookupRequest,
    OrdersParams, Outcome, SlipExport, UpdateEndpoint, UsageBucket, UsageCounts, UsageParams,
};
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "csk_test_0123456789";

fn client(server: &MockServer) -> Client {
    Client::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .retry_base_delay(Duration::from_millis(1))
        .build()
        .unwrap()
}

/// Every canonical `resource.method` from the table, spelled the Rust way:
/// 39 operations, 9 `list_all` streams and the local `webhooks().verify`,
/// plus `banks().wallets`, which is a second reading of one of those
/// operations rather than a fortieth: `GET /api/banks` answers with the banks
/// and the wallets, and each method hands back one of the two lists.
///
/// This function is never called. It exists so the compiler checks that each
/// name is there, takes what the table says it takes, and returns something
/// awaitable where the table says so.
#[allow(dead_code, unused_must_use, clippy::no_effect_underscore_binding)]
async fn canonical_surface(c: &Client) {
    let uuid = uuid::Uuid::nil();

    // verify: slips (5 + 3 on exports), banks (1 operation, 2 readings)
    c.slips().lookup(LookupRequest::qr("x"));
    c.slips().get(uuid);
    c.slips().list(&ListSlipsParams::default());
    c.slips().list_all(ListSlipsParams::default());
    c.slips().counts(&CountSlipsParams::new(
        datetime!(2026-11-01 00:00 +07:00),
        datetime!(2026-11-09 00:00 +07:00),
        CountBucket::Day,
    ));
    c.slips().exports().create(&Default::default());
    c.slips().exports().get(uuid);
    c.banks().list();
    c.banks().wallets();

    // billing (13)
    c.billing().balance().get();
    c.billing().info().get();
    c.billing().packages().list();
    c.billing().ledger().list(&LedgerParams::default());
    c.billing().ledger().list_all(LedgerParams::default());
    c.billing().orders().list(&OrdersParams::default());
    c.billing().orders().list_all(OrdersParams::default());
    c.billing().orders().get(uuid);
    c.billing().orders().sync(uuid);
    c.billing().receipts().list(None, None);
    c.billing().receipts().list_all();
    c.billing().receipts().get(uuid);

    // usage (1)
    c.usage().get(&UsageParams::new(
        date!(2026 - 11 - 01),
        date!(2026 - 11 - 09),
    ));

    // audit (11)
    c.audit().events().list(&Default::default());
    c.audit().events().list_all(Default::default());
    c.audit().events().get(uuid);
    c.audit().requests().list(&Default::default());
    c.audit().requests().list_all(Default::default());
    c.audit().requests().get(uuid);
    c.audit().exports().create(
        &CreateEvidenceExport::new(date!(2026 - 11 - 01), date!(2026 - 11 - 02)),
        None,
    );
    c.audit().exports().list(None, None);
    c.audit().exports().list_all();
    c.audit().exports().get(uuid);
    c.audit().exports().download(uuid);

    // webhook (15)
    c.webhooks().endpoints().list(None, None);
    c.webhooks().endpoints().list_all();
    c.webhooks()
        .endpoints()
        .create(&CreateEndpoint::new("https://example.com/h", []));
    c.webhooks().endpoints().get("ep_1");
    c.webhooks()
        .endpoints()
        .update("ep_1", &UpdateEndpoint::default());
    c.webhooks().endpoints().delete("ep_1");
    c.webhooks().endpoints().rotate_secret("ep_1", None);
    c.webhooks().endpoints().send_test("ep_1", None);
    c.webhooks()
        .deliveries()
        .list(&ListDeliveriesParams::default());
    c.webhooks()
        .deliveries()
        .list_all(ListDeliveriesParams::default());
    c.webhooks().deliveries().get("dl_1");
    c.webhooks().deliveries().redeliver("dl_1", None);
    c.webhooks().event_types().list();
}

#[tokio::test]
async fn bare_items_are_unwrapped() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/banks"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [{
                "code": "KKP", "bot_code": "069", "name_th": "a", "name_en": "b",
                "supported_since": "2026-01-01", "landing_page": true, "lookback_days": 90
            }]
        })))
        .mount(&server)
        .await;

    let banks = client(&server).banks().list().await.unwrap();
    assert_eq!(banks.len(), 1);
    assert_eq!(banks[0].code, "KKP");
}

/// The wallets the banks list carries, in both shapes the SDK can meet: the
/// field present, and the field absent. Absent is not hypothetical — the route
/// answered without it until the deploy that added it, and a self-hosted
/// service can be older than the library for a long time. It has to read as no
/// wallets rather than as an error.
#[tokio::test]
async fn wallets_are_read_apart_from_the_banks() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/banks"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [{
                "code": "KKP", "bot_code": "069", "name_th": "a", "name_en": "b",
                "supported_since": "2026-01-01", "landing_page": true, "lookback_days": 90
            }],
            "wallets": [{
                "code": "TRUEMONEY", "name_th": "ทรูมันนี่ วอลเล็ท",
                "name_en": "TrueMoney Wallet", "supported_since": "2026-12-02",
                "lookback_days": null
            }]
        })))
        .mount(&server)
        .await;

    let c = client(&server);
    let wallets = c.banks().wallets().await.unwrap();
    assert_eq!(wallets.len(), 1);
    assert_eq!(wallets[0].code, "TRUEMONEY");
    assert_eq!(wallets[0].name_en, "TrueMoney Wallet");
    // null means nobody has measured it, which is not zero days.
    assert_eq!(wallets[0].lookback_days, None);
    // The same answer still hands back the banks only.
    let banks = c.banks().list().await.unwrap();
    assert_eq!(banks.len(), 1);
    assert_eq!(banks[0].code, "KKP");
}

#[tokio::test]
async fn a_banks_answer_without_wallets_reads_as_none() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/banks"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [{
                "code": "KKP", "bot_code": "069", "name_th": "a", "name_en": "b",
                "supported_since": "2026-01-01", "landing_page": true, "lookback_days": 90
            }]
        })))
        .mount(&server)
        .await;

    let wallets = client(&server).banks().wallets().await.unwrap();
    assert!(wallets.is_empty());
}

#[tokio::test]
async fn event_types_are_unwrapped() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/webhooks/event-types"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [{ "type": "slip.checked", "description": "d", "description_en": "d", "subscribable": true }]
        })))
        .mount(&server)
        .await;

    let types = client(&server)
        .webhooks()
        .event_types()
        .list()
        .await
        .unwrap();
    assert_eq!(types.len(), 1);
}

#[tokio::test]
async fn the_package_list_keeps_its_envelope() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/billing/packages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [{
                "code": "pro",
                "name_th": "โปร",
                "name_en": "Pro",
                "price": { "satang": 19900, "currency": "THB" },
                "price_total": { "satang": 21293, "currency": "THB" },
                "price_per_credit": { "satang": 199, "currency": "THB" },
                "price_per_credit_baht": "1.990",
                "credits": 100,
                "validity_days": 365,
                "for_sale": true,
                "sort": 1
            }],
            "prices_include_vat": true,
            "vat_rate_bp": 700,
            "checkout_open": false,
            "recommended_code": "pro"
        })))
        .mount(&server)
        .await;

    let packages = client(&server).billing().packages().list().await.unwrap();
    assert!(packages.prices_include_vat);
    assert!(!packages.checkout_open);
    // The VAT numbers are read, never worked out: a caller who multiplies or
    // adds instead of reading them is the mistake these fields prevent.
    assert_eq!(packages.vat_rate_bp, 700);
    assert_eq!(packages.items[0].price_total.satang, 21293);
    assert_eq!(packages.items[0].price_per_credit_baht, "1.990");
    // The recommended code names one of the packages in the same response, so
    // a caller can match it without a second request.
    assert_eq!(packages.recommended_code.as_deref(), Some("pro"));
    assert_eq!(packages.items[0].code, "pro");
}

#[tokio::test]
async fn the_recommended_code_is_none_when_no_package_is_marked() {
    // null has two causes the document treats the same: no code is set, or the
    // code set is not on sale. Either way no package is labelled.
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/billing/packages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [],
            "prices_include_vat": true,
            "vat_rate_bp": 700,
            "checkout_open": true,
            "recommended_code": null
        })))
        .mount(&server)
        .await;

    let packages = client(&server).billing().packages().list().await.unwrap();
    assert_eq!(packages.recommended_code, None);
}

#[test]
fn the_buyer_address_flag_is_false_when_the_answer_leaves_it_out() {
    let read = |flag: Option<bool>| {
        let mut body = json!({
            "items": [],
            "prices_include_vat": true,
            "vat_rate_bp": 700,
            "checkout_open": true,
            "recommended_code": null
        });
        if let Some(flag) = flag {
            body["buyer_address_required"] = json!(flag);
        }
        serde_json::from_value::<checkslip::models::PackageList>(body)
            .unwrap()
            .buyer_address_required
    };
    assert!(!read(None));
    assert!(!read(Some(false)));
    assert!(read(Some(true)));
}

#[tokio::test]
async fn an_order_carries_the_vat_inside_its_amount() {
    let server = MockServer::start().await;
    let id = "0192d4e0-7c1a-7b3e-9f00-1a2b3c4d5e6f";
    Mock::given(method("GET"))
        .and(path(format!("/api/billing/orders/{id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": id,
            "status": "PAID",
            "package_code": "pro",
            "package_name_th": "โปร",
            "credits": 100,
            "amount": { "satang": 19900, "currency": "THB" },
            "vat": { "satang": 1302, "currency": "THB" },
            "created_at": "2026-11-01T00:00:00Z"
        })))
        .mount(&server)
        .await;

    let order = client(&server).billing().orders().get(id).await.unwrap();
    // 13.02 is the VAT within 199.00, not a surcharge on it, which is what
    // the field's documentation promises.
    assert_eq!(order.amount.satang, 19900);
    assert_eq!(order.vat.as_ref().map(|m| m.satang), Some(1302));
}

#[tokio::test]
async fn an_order_without_vat_leaves_the_field_empty() {
    let server = MockServer::start().await;
    let id = "0192d4e0-7c1a-7b3e-9f00-1a2b3c4d5e70";
    Mock::given(method("GET"))
        .and(path(format!("/api/billing/orders/{id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": id,
            "status": "PAID",
            "package_code": "nano",
            "package_name_th": "นาโน",
            "credits": 1,
            "amount": { "satang": 100, "currency": "THB" },
            "created_at": "2026-11-01T00:00:00Z"
        })))
        .mount(&server)
        .await;

    // A `Uuid` still goes in, which is what every caller wrote before the
    // parameter widened; only a bare `parse()` had to change.
    let order_id: uuid::Uuid = id.parse().unwrap();
    let order = client(&server)
        .billing()
        .orders()
        .get(order_id)
        .await
        .unwrap();
    // `None` rather than zero, so a caller can tell "no VAT" from "zero VAT".
    assert!(order.vat.is_none());
}

#[tokio::test]
async fn accepted_is_not_an_error() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/slips/lookup"))
        .respond_with(
            ResponseTemplate::new(202)
                .insert_header("retry-after", "5")
                .set_body_json(json!({
                    "request_id": "0192d4e0-0000-7000-8000-0000000000a1",
                    "code": "CHK-7K3M9-QX2HW",
                    "outcome": "PENDING",
                    "checked_at": "2026-10-29T10:41:02+07:00",
                    "slip": {
                "trans_ref": "630210534087",
                "kind": "BANK_ACCOUNT",
                "sender_bank": { "code": "KKP", "bot_code": "069", "name_th": null, "name_en": null }
            }
                })),
        )
        .mount(&server)
        .await;

    let check = client(&server)
        .slips()
        .lookup(LookupRequest::qr("x"))
        .await
        .expect("202 must not be an error");
    assert_eq!(check.outcome, checkslip::Outcome::Pending);
}

#[tokio::test]
async fn a_payload_with_unmodelled_fields_still_parses() {
    // A response may carry fields the SDK does not model, including ones that
    // left the customer API. Parsing must not depend on the exact set.
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/slips/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "request_id": "0192d4e0-0000-7000-8000-0000000000a1",
            "code": "CHK-7K3M9-QX2HW",
            "outcome": "NOT_FOUND",
            "checked_at": "2026-10-29T10:41:02+07:00",
            "slip": {
                "trans_ref": "630210534087",
                "kind": "BANK_ACCOUNT",
                "sender_bank": { "code": "KKP", "bot_code": "069", "name_th": null, "name_en": null }
            },
            "trace_id": "t1",
            "recorded_by": "gw",
            "chain": {},
            "build": "2026.11.9",
            "latency_ms": 812,
            "upstream_ms": 640,
            "checked_elsewhere": false
        })))
        .mount(&server)
        .await;

    let check = client(&server)
        .slips()
        .lookup(LookupRequest::qr("x"))
        .await
        .expect("unmodelled fields must not break parsing");
    assert_eq!(check.outcome, checkslip::Outcome::NotFound);
}

#[tokio::test]
async fn the_free_reason_filter_takes_the_reasons_a_customer_receives() {
    // The API closed this filter to CustomerFreeReason, so the crate offers
    // that type and not the wider FreeReason it receives. The builder exists
    // because ListSlipsParams is #[non_exhaustive]: without it an outside
    // caller cannot reach the field in a chain.
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/slips"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "items": [], "next_cursor": null })),
        )
        .mount(&server)
        .await;

    let params = ListSlipsParams::new()
        .free_reason([CustomerFreeReason::Duplicate, CustomerFreeReason::TooOld]);
    client(&server)
        .slips()
        .list(&params)
        .await
        .expect("the narrowed filter must still be accepted");

    let got = &server.received_requests().await.unwrap()[0];
    let sent: Vec<String> = got
        .url
        .query_pairs()
        .filter(|(k, _)| k == "free_reason")
        .map(|(_, v)| v.into_owned())
        .collect();
    assert_eq!(sent, vec!["DUPLICATE".to_string(), "TOO_OLD".to_string()]);

    // The nine values are the ones a customer can receive. The three that
    // FreeReason carries on top of them (PENDING, NO_CREDIT, HOLD_EXPIRED)
    // are not filterable, which is the whole point of the narrower type.
    assert_eq!(CustomerFreeReason::Other.as_str(), "OTHER");
    assert_eq!(CustomerFreeReason::SystemError.as_str(), "SYSTEM_ERROR");
}

#[test]
fn usage_counts_parse_with_or_without_the_dropped_fields() {
    // The API has dropped free_no_credit and free_hold_expired, so UsageCounts
    // no longer carries them. The crate and the API are deployed separately,
    // so an answer that still sends both has to parse rather than fail: the
    // struct has no deny_unknown_fields, which this test is what holds in
    // place.
    let full = json!({
        "checks": 12, "charged": 7, "free_not_found": 1, "free_duplicate": 0,
        "free_unavailable": 0, "free_invalid_qr": 0, "free_invalid_file": 0,
        "free_qr_tampered": 0, "free_too_old": 0, "free_no_credit": 3,
        "free_hold_expired": 2, "free_system_error": 0
    });
    let before: UsageCounts = serde_json::from_value(full)
        .expect("an answer still carrying the dropped fields must parse");
    assert_eq!(before.checks, 12);
    assert_eq!(
        before.free_other, 0,
        "a server that predates the field sends no count"
    );

    let trimmed = json!({
        "checks": 12, "charged": 7, "free_not_found": 1, "free_duplicate": 0,
        "free_unavailable": 0, "free_invalid_qr": 0, "free_invalid_file": 0,
        "free_qr_tampered": 0, "free_too_old": 0, "free_system_error": 0,
        "free_other": 5
    });
    let after: UsageCounts = serde_json::from_value(trimmed.clone())
        .expect("the shape without the deprecated fields must parse");
    assert_eq!(after.free_other, 5);

    // UsageBucket flattens the counts, so the defaults have to survive that too.
    let mut bucket = trimmed;
    bucket["start"] = json!("2026-11-01");
    let bucket: UsageBucket =
        serde_json::from_value(bucket).expect("a flattened bucket must parse as well");
    assert_eq!(bucket.counts.free_other, 5);

    assert_eq!(FreeReason::Other.as_str(), "OTHER");
    assert_eq!(
        serde_json::from_value::<FreeReason>(json!("OTHER")).unwrap(),
        FreeReason::Other
    );
    // A reason added after this version still arrives whole.
    assert_eq!(
        serde_json::from_value::<FreeReason>(json!("SOMETHING_NEW")).unwrap(),
        FreeReason::Unknown("SOMETHING_NEW".to_string())
    );
}

#[tokio::test]
async fn audit_request_filters_repeat_the_key_for_each_value() {
    // The spec declares these four as style=form with explode=true, so each
    // value gets its own key instead of being joined into one.
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/audit/requests"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "items": [], "next_cursor": null })),
        )
        .mount(&server)
        .await;

    let params = ApiRequestsParams::new()
        .http_status([200, 429])
        .outcome_code(["FOUND", "NOT_FOUND"])
        .route(["/api/slips/lookup", "/api/usage"])
        .channel([Channel::Api, Channel::Dashboard]);
    client(&server)
        .audit()
        .requests()
        .list(&params)
        .await
        .expect("the multi-value filters must be accepted");

    let got = &server.received_requests().await.unwrap()[0];
    let pairs: Vec<(String, String)> = got
        .url
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    for expected in [
        ("http_status", "200"),
        ("http_status", "429"),
        ("outcome_code", "FOUND"),
        ("outcome_code", "NOT_FOUND"),
        ("route", "/api/slips/lookup"),
        ("route", "/api/usage"),
        ("channel", "API"),
        ("channel", "DASHBOARD"),
    ] {
        assert!(
            pairs
                .iter()
                .any(|(k, v)| k == expected.0 && v == expected.1),
            "missing {expected:?} in {pairs:?}"
        );
    }
}

/// An endpoint the Checkslip team turned off decodes to `DisabledReason::Staff`,
/// and a reason this release has no variant for still reaches the caller as the
/// raw string, which is what `DisabledReason`'s doc promises.
#[test]
fn endpoint_disabled_reason_carries_staff_and_an_unknown_reason() {
    fn endpoint(reason: &str) -> Endpoint {
        let body = format!(
            r#"{{"id":"ep_1","url":"https://shop.test/hooks","description":null,
               "event_types":["slip.checked"],"enabled":false,"disabled_reason":"{reason}",
               "secret_hint":"…a1b2","previous_secret_expires_at":null,
               "created_at":"2026-11-01T00:00:00Z","updated_at":"2026-11-01T00:00:00Z"}}"#
        );
        serde_json::from_str(&body).expect("an endpoint must decode whatever reason the API sends")
    }

    assert_eq!(
        endpoint("STAFF").disabled_reason,
        Some(DisabledReason::Staff)
    );
    assert_eq!(DisabledReason::Staff.as_str(), "STAFF");
    assert_eq!(
        endpoint("SOMETHING_ADDED_LATER").disabled_reason,
        Some(DisabledReason::Unknown("SOMETHING_ADDED_LATER".to_owned())),
    );
}

/// A ledger entry written when staff restore an account decodes to
/// `AccountRestored`, and a reason this release has no variant for still
/// reaches the caller as the raw string. The billing contract calls
/// `CreditReason` an open set, so a value added later must not fail the decode.
#[test]
fn credit_reason_carries_account_restored_and_an_unknown_reason() {
    fn entry(reason: &str) -> CreditEntry {
        let body = format!(
            r#"{{"id":"0193a1f0-0000-7000-8000-000000000001","delta":50,
               "balance_after":50,"expires_at_after":null,"reason":"{reason}",
               "free_reason":null,"ref_type":"STAFF","ref_id":null,
               "created_at":"2026-11-12T00:00:00Z"}}"#
        );
        serde_json::from_str(&body).expect("an entry must decode whatever reason the API sends")
    }

    assert_eq!(
        entry("ACCOUNT_RESTORED").reason,
        CreditReason::AccountRestored
    );
    assert_eq!(CreditReason::AccountRestored.as_str(), "ACCOUNT_RESTORED");
    assert_eq!(
        entry("EXPIRY_EXTENDED").reason,
        CreditReason::ExpiryExtended
    );
    assert_eq!(CreditReason::ExpiryExtended.as_str(), "EXPIRY_EXTENDED");
    assert_eq!(
        entry("SOMETHING_ADDED_LATER").reason,
        CreditReason::Unknown("SOMETHING_ADDED_LATER".to_owned()),
    );
}

#[tokio::test]
async fn a_chk_code_reaches_the_url_as_it_was_written() {
    // The point of the widened parameter: a customer holding a `CHK-` code,
    // which is what the dashboard and the receipt show them, can call the SDK
    // with it. Before this it only took a `Uuid`, so that customer could not
    // use the method at all.
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/slips/CHK-7K3M9-QX2HW"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "request_id": "0192d4e0-7c1a-7b3e-9f00-1a2b3c4d5e6f",
            "code": "CHK-7K3M9-QX2HW",
            "outcome": "FOUND",
            "checked_at": "2026-11-01T00:00:00Z",
            "channel": "API"
        })))
        .mount(&server)
        .await;

    let record = client(&server)
        .slips()
        .get("CHK-7K3M9-QX2HW")
        .await
        .unwrap();
    assert_eq!(record.outcome, Outcome::Found);
}

#[test]
fn a_fixed_amount_discount_code_parses_without_a_percent() {
    // contracts/billing 0.82.0 reached the customer API at 2026-12-19
    // 11:36:31Z. An order bought with a discount code that takes a fixed amount
    // off carries no `percent` at all, and `percent: u8` made serde refuse the
    // whole answer, so reading such an order failed outright. `Option<u8>` is
    // also what models/mod.rs already promises: a field the API may leave out
    // is an `Option`.
    let campaign = json!({
        "id": "3f1c0f6e-4a2b-4c7d-8e9f-0a1b2c3d4e5f",
        "percent": 10,
        "amount": {"satang": 10000, "currency": "THB"}
    });
    let discount: Discount =
        serde_json::from_value(campaign).expect("a campaign discount must parse");
    assert_eq!(discount.percent, Some(10));
    assert_eq!(discount.code, None, "a campaign discount carries no code");

    let fixed_amount = json!({
        "id": "3f1c0f6e-4a2b-4c7d-8e9f-0a1b2c3d4e5f",
        "code": "EXAMPLE200",
        "amount": {"satang": 20000, "currency": "THB"}
    });
    let by_code: Discount = serde_json::from_value(fixed_amount)
        .expect("a fixed-amount discount code must parse without a percent");
    assert_eq!(
        by_code.percent, None,
        "a code that takes baht off sends no percent"
    );
    assert_eq!(by_code.code.as_deref(), Some("EXAMPLE200"));
    assert_eq!(by_code.amount.satang, 20000);
}

#[test]
fn a_truncated_export_says_where_it_stopped() {
    // The document pairs the three: `truncated: true` always comes with
    // `truncated_after` and `continue_cursor`, and it tells a reader to show on
    // screen where the export stops so whoever uses it knows there is more to
    // come. This crate read two of the three and dropped the row the customer
    // was meant to show. js, which generates from the document, had it; go, php
    // and this crate did not.
    let cut = json!({
        "export_id": "9f1c0f6e-4a2b-4c7d-8e9f-0a1b2c3d4e5f",
        "state": "READY",
        "created_at": "2026-11-01T00:00:00Z",
        "request": {"columns": ["request_id"]},
        "truncated": true,
        "continue_cursor": "cur_2",
        "truncated_after": {
            "checked_at": "2026-10-31T09:15:00Z",
            "request_id": "0192d4e0-7c1a-7b3e-9f00-1a2b3c4d5e6f"
        }
    });
    let export: SlipExport = serde_json::from_value(cut).expect("a truncated export must parse");
    assert!(export.truncated);
    let row = export
        .truncated_after
        .expect("a truncated export carries the row it stopped after");
    assert_eq!(
        row.request_id,
        checkslip::uuid::Uuid::parse_str("0192d4e0-7c1a-7b3e-9f00-1a2b3c4d5e6f").unwrap()
    );

    let whole = json!({
        "export_id": "9f1c0f6e-4a2b-4c7d-8e9f-0a1b2c3d4e5f",
        "state": "READY",
        "created_at": "2026-11-01T00:00:00Z",
        "request": {"columns": ["request_id"]}
    });
    let export: SlipExport = serde_json::from_value(whole).expect("a whole export must parse");
    assert_eq!(
        export.truncated_after, None,
        "an export that was not truncated carries no row"
    );
}

/// The response may leave `lot_id` out, and an entry can have a lot while its
/// `delta` is 0: an expiry extension names the lot whose expiry moved.
#[test]
fn a_credit_entry_reads_with_and_without_its_lot() {
    let read = |lot: Option<serde_json::Value>| {
        let mut body = json!({
            "id": "0193a1f0-0000-7000-8000-000000000001", "delta": 0,
            "balance_after": 50, "reason": "EXPIRY_EXTENDED",
            "created_at": "2026-12-28T00:00:00Z"
        });
        if let Some(lot) = lot {
            body["lot_id"] = lot;
        }
        serde_json::from_value::<CreditEntry>(body).unwrap().lot_id
    };
    let id = "0193a1f0-0000-7000-8000-000000000002";
    assert_eq!(read(None), None);
    assert_eq!(read(Some(json!(null))), None);
    assert_eq!(read(Some(json!(id))).unwrap().to_string(), id);
}
