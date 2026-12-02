//! A smoke test against the real API, for Brennan's "it has to actually work"
//! (pm h-mx6bobcf28b050). Run it with
//!
//! ```text
//! CHECKSLIP_SMOKE_KEY_FILE=/path/to/key SMOKE_IMAGE=/path/to/slip.jpg \
//!     cargo run --example smoke --all-features
//! ```
//!
//! The key is read from the file named, not from the environment: a key in an
//! environment variable is inherited by every child process and shows up in
//! `ps` for as long as the command runs. The file path is not secret.
//!
//! The steps are cheapest first: free lists, a lookup that cannot be charged,
//! the reads each scope of the key reaches, and one lookup of a slip from an
//! actual transfer. A
//! lookup is only charged when it finds a transfer, so looking up a slip that
//! is already in the history costs nothing and can be repeated.
//!
//! The same eight steps exist in go, php and js, so the four results can be
//! read side by side.
use checkslip::{
    Client, CreateEndpoint, EndpointWithSecret, EventType, LookupRequest, Outcome, PartyKind,
    SlipData, UpdateEndpoint,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let key_file = std::env::var("CHECKSLIP_SMOKE_KEY_FILE")
        .map_err(|_| "set CHECKSLIP_SMOKE_KEY_FILE to the file holding the key")?;
    let client = Client::new(std::fs::read_to_string(&key_file)?.trim())?;
    let mut failed = 0;

    // 1. a free list, which also proves the key and the base URL
    match client.banks().list().await {
        Ok(banks) => println!("PASS  banks: {} banks", banks.len()),
        Err(e) => {
            failed += 1;
            println!("FAIL  banks: {e}");
        }
    }

    // 2. an unreadable QR: the API answers 422 INVALID_QR and charges nothing,
    //    so this proves the error path without spending a credit
    match client
        .slips()
        .lookup(LookupRequest::qr("not-a-qr-payload"))
        .await
    {
        Ok(_) => {
            failed += 1;
            println!("FAIL  invalid qr: the call succeeded, which it must not");
        }
        Err(e) => {
            let code = e.code().unwrap_or("");
            if code == "INVALID_QR" {
                println!("PASS  invalid qr: typed error, code {code}");
            } else {
                failed += 1;
                println!("FAIL  invalid qr: expected INVALID_QR, got {e}");
            }
        }
    }

    // 3. the reads, one per scope the key carries. Each one asks a different
    //    service, so a failure here names which side is unhappy.
    match client
        .slips()
        .list(&checkslip::ListSlipsParams::default().limit(2))
        .await
    {
        Ok(page) => {
            let first = page
                .items
                .first()
                .map(|r| r.code.clone())
                .unwrap_or_else(|| "(no rows)".into());
            println!(
                "PASS  history page (slip:read): {} rows, first code {first}",
                page.items.len()
            );
        }
        Err(e) => {
            failed += 1;
            println!("FAIL  history page (slip:read): {e}");
        }
    }

    match client.billing().balance().get().await {
        Ok(balance) => println!(
            "PASS  credit balance (billing:read): {} credits left",
            balance.credits
        ),
        Err(e) => {
            failed += 1;
            println!("FAIL  credit balance (billing:read): {e}");
        }
    }

    // ListSlipsParams has a `limit()` builder; AuditEventsParams is
    // #[non_exhaustive] with no builder, so from outside the crate the only way
    // to set a field is to take the default and assign. Both work, but a reader
    // moving between the two has to notice.
    let mut events = checkslip::AuditEventsParams::default();
    events.limit = Some(1);
    match client.audit().events().list(&events).await {
        Ok(page) => println!("PASS  audit events (audit:read): {} rows", page.items.len()),
        Err(e) => {
            failed += 1;
            println!("FAIL  audit events (audit:read): {e}");
        }
    }

    match client.webhooks().endpoints().list(Some(5), None).await {
        Ok(page) => println!(
            "PASS  webhook endpoints (webhook:read): {} endpoints",
            page.items.len()
        ),
        Err(e) => {
            failed += 1;
            println!("FAIL  webhook endpoints (webhook:read): {e}");
        }
    }

    match client.webhooks().event_types().list().await {
        Ok(types) => println!(
            "PASS  event types (webhook:read): {} event types",
            types.len()
        ),
        Err(e) => {
            failed += 1;
            println!("FAIL  event types (webhook:read): {e}");
        }
    }

    // The only part that writes. Everything it creates is deleted before it
    // returns, including when a check in the middle fails: an endpoint left
    // behind on a real account would keep receiving deliveries.
    //
    // It needs a key that may write webhooks. With a read-only key the API
    // refuses the create and this says so instead of counting a failure, so
    // one file works with either key.
    match endpoint_lifecycle(&client).await {
        Ok(note) => println!("PASS  webhook endpoint lifecycle (webhook:write): {note}"),
        Err(e) => {
            failed += 1;
            println!("FAIL  webhook endpoint lifecycle (webhook:write): {e}");
        }
    }

    // 4. one lookup of the TrueMoney wallet slip pm supplied.
    //
    // Skipped when no image is given, rather than ending the run: a lookup
    // that finds a transfer costs a credit, so it cannot be the default, and
    // the steps above are worth having without it. The other three SDKs skip
    // it the same way.
    let Ok(path) = std::env::var("SMOKE_IMAGE") else {
        println!("SKIP  wallet slip image: set SMOKE_IMAGE to run it");
        return finish(failed);
    };
    let bytes = std::fs::read(&path)?;
    match client.slips().lookup(LookupRequest::image(bytes)).await {
        Err(e) => {
            failed += 1;
            println!("FAIL  wallet slip: {e}");
        }
        Ok(check) => {
            println!(
                "PASS  wallet slip: outcome {:?}, code {}",
                check.outcome, check.code
            );
            if !check.code.starts_with("CHK-") {
                failed += 1;
                println!("FAIL  code does not look like a code: {}", check.code);
            }
            match &check.slip {
                SlipData::Summary(s) => {
                    let kind = s.kind.as_ref();
                    println!(
                        "      summary · kind {kind:?} · sender_bank {:?}",
                        s.sender_bank.is_some()
                    );
                    if kind != Some(&PartyKind::Wallet) {
                        failed += 1;
                        println!("FAIL  expected the sender kind to be WALLET, got {kind:?}");
                    }
                    match &s.sender_wallet {
                        Some(w) => println!("      sender_wallet code {}", w.code),
                        None => {
                            failed += 1;
                            println!("FAIL  a wallet slip with no sender_wallet");
                        }
                    }
                }
                SlipData::Full(_) => println!("      full slip (not a duplicate this time)"),
                other => println!("      {other:?}"),
            }
            if check.outcome == Outcome::Duplicate {
                println!("      (DUPLICATE: this slip has been looked up before)");
            }
        }
    }

    finish(failed)
}

/// Prints the verdict and ends the process with 1 if anything failed.
fn finish(failed: u32) -> Result<(), Box<dyn std::error::Error>> {
    println!(
        "\n{}",
        if failed == 0 {
            "rust: ALL PASS"
        } else {
            "rust: FAILURES"
        }
    );
    std::process::exit(if failed == 0 { 0 } else { 1 });
}

/// Walks one webhook endpoint through its whole life and deletes it again.
///
/// Written as its own function so that every exit path runs the same cleanup:
/// the work is done in an inner block whose error is held, the endpoint is
/// deleted, and only then is the error returned.
async fn endpoint_lifecycle(client: &Client) -> Result<String, Box<dyn std::error::Error>> {
    let url = format!(
        "https://example.com/checkslip-sdk-smoke/{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    );
    // Only a type the API reports as subscribable is accepted here.
    // `EventType` also holds `WebhookTest`, which the API refuses in this
    // field with `UNKNOWN_EVENT_TYPE`: it is a type the API sends, not one you
    // can subscribe to.
    let req = CreateEndpoint::new(&url, [EventType::SlipChecked])
        .description("checkslip SDK smoke test, deleted in the same run");
    let created = match client.webhooks().endpoints().create(&req).await {
        Ok(created) => created,
        Err(e) => {
            return match e.code() {
                Some("FORBIDDEN") => Ok("skipped: this key cannot write webhooks".to_owned()),
                Some("ENDPOINT_LIMIT_REACHED") => Ok(
                    "skipped: the account is at its endpoint limit, so nothing was created"
                        .to_owned(),
                ),
                _ => Err(e.into()),
            };
        }
    };
    let id = created.endpoint.id.clone();

    let outcome = lifecycle_checks(client, &created, &url).await;

    // Runs whether the checks passed or failed. A delete that fails is printed
    // rather than returned: it must not replace the failure that led here, and
    // it has to be said out loud because it leaves something behind on a real
    // account. `ENDPOINT_NOT_FOUND` means the checks already deleted it.
    if let Err(e) = client.webhooks().endpoints().delete(&id).await {
        if e.code() != Some("ENDPOINT_NOT_FOUND") {
            println!("      LEFT BEHIND: delete {id} failed: {e}");
        }
    }
    outcome
}

/// The checks themselves, so that the caller can clean up after any of them.
async fn lifecycle_checks(
    client: &Client,
    created: &EndpointWithSecret,
    url: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let endpoints = client.webhooks().endpoints();
    let id = created.endpoint.id.as_str();
    let mut done = Vec::new();

    if created.endpoint.url != url {
        return Err(format!("url came back as {}", created.endpoint.url).into());
    }
    // Whether the secret arrived is worth checking. The value itself is never
    // printed, and `SigningSecret` keeps it out of `Debug` output too.
    if created.secret.expose().is_empty() {
        return Err("create returned no secret".into());
    }
    done.push(format!("created {id}"));

    let fetched = endpoints.get(id).await?;
    if fetched.url != url {
        return Err(format!("get returned {}", fetched.url).into());
    }
    if !fetched.enabled {
        return Err("a new endpoint should be enabled".into());
    }
    let hint_before = fetched.secret_hint.clone();

    let note = "checkslip SDK smoke test, updated then deleted";
    let patch = UpdateEndpoint::new().description(Some(note.to_owned()));
    let updated = endpoints.update(id, &patch).await?;
    if updated.description.as_deref() != Some(note) {
        return Err("update did not return the new description".into());
    }
    done.push("updated".to_owned());

    let rotation = endpoints.rotate_secret(id, None).await?;
    let after = endpoints.get(id).await?;
    if after.secret_hint == hint_before {
        return Err("the secret hint did not change, so the secret may not have".into());
    }
    done.push(format!(
        "secret rotated, old one signs until {}",
        rotation.previous_secret_expires_at.date()
    ));

    let delivery = endpoints.send_test(id, None).await?;
    done.push(format!("test delivery {}", delivery.id));

    // Deleted here, not only by the caller, so that the delete is itself
    // checked and the endpoint is gone before anything else runs.
    endpoints.delete(id).await?;
    done.push("deleted".to_owned());
    match endpoints.get(id).await {
        Ok(_) => return Err("the endpoint is still readable after delete".into()),
        Err(e) if e.status() == Some(404) => done.push("gone".to_owned()),
        Err(e) => return Err(e.into()),
    }

    Ok(done.join(", "))
}
