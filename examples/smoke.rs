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
use checkslip::{Client, LookupRequest, Outcome, PartyKind, SlipData};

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

    // 4. one lookup of the TrueMoney wallet slip pm supplied
    let path = std::env::var("SMOKE_IMAGE")?;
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
