//! A smoke test against the real API, for Brennan's "it has to actually work"
//! (pm h-mx6bobcf28b050). Run with the QA key in CHECKSLIP_API_KEY and the
//! slip image path in SMOKE_IMAGE.
//!
//! Three steps, cheapest first: a free list, a lookup that cannot be charged,
//! and one real lookup.
use checkslip::{Client, LookupRequest, Outcome, PartyKind, SlipData};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::from_env()?;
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

    // 3. one lookup of the TrueMoney wallet slip pm supplied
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
