# Changelog

All notable changes to this crate are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the crate uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.21.0](https://github.com/Checkslip/sdk-rust/compare/v0.20.4...v0.21.0) (2026-12-26)


### Features

* a credit entry's reason can say EXPIRY_EXTENDED, when our team moves the expiry of credits to a later date ([42d570f](https://github.com/Checkslip/sdk-rust/commit/42d570f8727499fe6fa18e2e847a68c18141797d))
* PackageList.buyer_address_required says whether individuals, not only companies, must give an address in the receipt details before a purchase ([a412c04](https://github.com/Checkslip/sdk-rust/commit/a412c04f8f9d0d10506aab38b5a87268e2709395))

## [0.20.4](https://github.com/Checkslip/sdk-rust/compare/v0.20.3...v0.20.4) (2026-12-21)


### Miscellaneous Chores

* release 0.20.4 to carry the Thai anchor line ([0ea7266](https://github.com/Checkslip/sdk-rust/commit/0ea72663c4833c3bb68f1cf6e015d579b1647bb5))

## [0.20.3](https://github.com/Checkslip/sdk-rust/compare/v0.20.2...v0.20.3) (2026-12-20)


### Bug Fixes

* Usage.as_of documents the settlement cutoff and its 1 minute lag ([138971f](https://github.com/Checkslip/sdk-rust/commit/138971f06e672140074ebb5674feb38b5c60aee8))

## [0.20.2](https://github.com/Checkslip/sdk-rust/compare/v0.20.1...v0.20.2) (2026-12-19)


### Bug Fixes

* export fields stay None for a FAILED file ([4617f04](https://github.com/Checkslip/sdk-rust/commit/4617f0477bca078ae30de5b09e8016a50f7bb4a3))

## [0.20.1](https://github.com/Checkslip/sdk-rust/compare/v0.20.0...v0.20.1) (2026-12-19)


### Bug Fixes

* **audit:** give the export states one wording in each language ([3a2fe81](https://github.com/Checkslip/sdk-rust/commit/3a2fe81a5f1252818811e0d3156830bfe2783f7b))
* **audit:** the document's words for every evidence export field ([5e824fe](https://github.com/Checkslip/sdk-rust/commit/5e824fe20e3e42fa4a1c7ab60034400ba09bd98e))

## [0.20.0](https://github.com/Checkslip/sdk-rust/compare/v0.19.0...v0.20.0) (2026-12-19)


### Features

* **slips:** say where a truncated export stops ([fd6cffd](https://github.com/Checkslip/sdk-rust/commit/fd6cffd5e9ce6e9a343f96a9a822aefe6d551849))


### Bug Fixes

* **audit:** an export carries one stream, not two, and the field now names the value you pass (AUDIT_EVENTS) ([b87b1c0](https://github.com/Checkslip/sdk-rust/commit/b87b1c04c6dc8e8830250d89188eb03d844b1795), [883eee5](https://github.com/Checkslip/sdk-rust/commit/883eee5cb1395402500ca9d627404444d4390041))
* **audit:** say what the step-up proof actually is ([b7d3f53](https://github.com/Checkslip/sdk-rust/commit/b7d3f53e29e3851b6f351a221e67ec1a4d51a07a))
* **audit:** say which thing gets confirmed ([47ff1d8](https://github.com/Checkslip/sdk-rust/commit/47ff1d855fcac2daf1f6bc34b61dd99756c8fb88))
* **audit:** the export range is 31 days counting both ends ([e788ad2](https://github.com/Checkslip/sdk-rust/commit/e788ad217ed4e5978361ad25074901d8819ededd))

## [0.19.0](https://github.com/Checkslip/sdk-rust/compare/v0.18.1...v0.19.0) (2026-12-19)


### ⚠ BREAKING CHANGES

* **audit:** Actor no longer has an `assurance` field. Nothing read from it but `None`: customer audit routes answer from an allow-list that has never included it, so any code matching on it was matching on a value the API cannot send.
* **billing:** Discount.percent is now Option<u8>, not u8. Reading it as a plain u8 stops compiling; match or unwrap it, because a discount code of a fixed amount sends no percent at all.

### Bug Fixes

* **audit:** drop assurance from the audit actor ([242ee91](https://github.com/Checkslip/sdk-rust/commit/242ee91a3e77f0acea3a739b7514209febf00126))
* **billing:** a fixed-amount discount code sends no percent ([6a7aa35](https://github.com/Checkslip/sdk-rust/commit/6a7aa35cf0ee5d36e8a2ca86bfb0b3647306ec2b))

## [0.18.1](https://github.com/Checkslip/sdk-rust/compare/v0.18.0...v0.18.1) (2026-12-19)


### Bug Fixes

* say that a credit refusal is not kept for the idempotency key ([24c066e](https://github.com/Checkslip/sdk-rust/commit/24c066e376fa1558f5a263d8a7bc1ff078efcd95))

## [0.18.0](https://github.com/Checkslip/sdk-rust/compare/v0.17.0...v0.18.0) (2026-12-19)


### Features

* read recommended_code on the package list ([c7c6e0e](https://github.com/Checkslip/sdk-rust/commit/c7c6e0e5c62b3d8c8ba3558bf1f412f2fd012877))


### Bug Fixes

* move off a vulnerable serde_json and three yanked serde crates ([4f7f32b](https://github.com/Checkslip/sdk-rust/commit/4f7f32b382eda61e2cf2068b42b926c94b12f549))

## [0.17.0](https://github.com/Checkslip/sdk-rust/compare/v0.16.0...v0.17.0) (2026-12-03)


### Features

* read the supported wallets from the banks list ([78bcf7f](https://github.com/Checkslip/sdk-rust/commit/78bcf7f60ff09a96010ddba3b0ff0c5a15755b2c))


### Bug Fixes

* say the name is null per script, not per slip ([7a3a898](https://github.com/Checkslip/sdk-rust/commit/7a3a898323f67b08f759b42d18c5b010d6777d6c))


### Documentation

* when `kind` is `WALLET`, `account_masked` is the wallet's phone number with digits hidden, for example 087-xxx-7711, not an account number, so do not label it to your users as one

## [0.16.0](https://github.com/Checkslip/sdk-rust/compare/v0.15.0...v0.16.0) (2026-12-03)


### ⚠ BREAKING CHANGES

* `Party::kind` and `SlipSummary::kind` are now `PartyKind` instead of `Option<PartyKind>`.

  This change was first tagged 0.15.0, a version that never reached crates.io.
  Installing from crates.io takes you from 0.14.0 straight to 0.16.0, so the
  change arrives here instead.

  Anywhere you match or compare the field, drop one layer. `if let Some(kind) =
  party.kind` and `party.kind == Some(PartyKind::BankAccount)` no longer
  compile, and `.unwrap_or()`, `.as_ref()` and a `match` with `Some` and `None`
  arms on this field go with them. Reading the field plainly still compiles
  unchanged.

  Every answer the API gives now carries the field, and answers about older
  checks carry it too. An answer stored before the API began sending the field
  could be repeated for its `Idempotency-Key` without it; the last of those
  expired on 3 December 2026.

  The kind now always says which side holds the money. Read bank and wallet and
  use whichever one is set; a kind your code does not know means neither is.

### Features

* read the English description of a webhook event type ([8e516a2](https://github.com/Checkslip/sdk-rust/commit/8e516a2dc33281b48386968261a34f52973009ef))

## [0.15.0](https://github.com/Checkslip/sdk-rust/compare/v0.14.0...v0.15.0) (2026-12-03)

This version was tagged but never reached crates.io. The change below reached
crates.io users in [0.16.0](https://github.com/Checkslip/sdk-rust/releases/tag/v0.16.0).

### ⚠ BREAKING CHANGES

* `Party::kind` and `SlipSummary::kind` are now `PartyKind` instead of `Option<PartyKind>`.

  Anywhere you match or compare the field, drop one layer. `if let Some(kind) =
  party.kind` and `party.kind == Some(PartyKind::BankAccount)` no longer
  compile, and `.unwrap_or()`, `.as_ref()` and a `match` with `Some` and `None`
  arms on this field go with them. Reading the field plainly still compiles
  unchanged.

  Every answer the API gives now carries the field, and answers about older
  checks carry it too. An answer stored before the API began sending the field
  could be repeated for its `Idempotency-Key` without it; the last of those
  expired on 3 December 2026.

  The kind now always says which side holds the money. Read bank and wallet and
  use whichever one is set; a kind your code does not know means neither is.

### Features

* kind is always sent, so the field is no longer optional ([7f01271](https://github.com/Checkslip/sdk-rust/commit/7f012715db53bdf0ada14af8654ab99789dae345))


### Bug Fixes

* do not tell a Thai reader the transfer will show up later ([d2780d2](https://github.com/Checkslip/sdk-rust/commit/d2780d22a3c3ab1d15cc15a331d7eb8b915cd661))
* give the lookup one Thai name, and both reasons for a 503 ([97b8957](https://github.com/Checkslip/sdk-rust/commit/97b895758182847f4ad79f846846aacaf89222c8))
* name both reasons a lookup can answer 503 ([0c1013b](https://github.com/Checkslip/sdk-rust/commit/0c1013b10cec00b67481f411cfc01065f84e240c))
* use the API's own Thai word for a lookup in the Thai docs ([2f01ddc](https://github.com/Checkslip/sdk-rust/commit/2f01ddcb5ab8127384acd18910935777a12a0201))
* say an unknown outcome is not a payment, and name the source ([f48ff1d](https://github.com/Checkslip/sdk-rust/commit/f48ff1d1edfcb289951fa4124e85dae4d3ee1f09))
* say the source in the crate description, and list wallet ([fceb3c5](https://github.com/Checkslip/sdk-rust/commit/fceb3c57ba7c538f2e8a557a8d33c0c13d90e46a))
* say the source in the docs, and finish the 503 reason list ([c3b4ab3](https://github.com/Checkslip/sdk-rust/commit/c3b4ab334564eec2c2cc20e7fade815cf50648b9))
* say the source in the Thai rows the English pass missed ([789024e](https://github.com/Checkslip/sdk-rust/commit/789024ea304fa9e4321029d2e41a5739d26df09e))
* say the source wherever a wallet can answer, in both languages ([455ee9b](https://github.com/Checkslip/sdk-rust/commit/455ee9b76bfef114737aa167fa52403536b40fdd))
* say the source, not the bank, where a wallet can answer ([bedb777](https://github.com/Checkslip/sdk-rust/commit/bedb77768f8e1b8e262dfd75aa489c571bc4faf5))
* scope the NOT_SEEN wording to a bank slip ([b9d9d6a](https://github.com/Checkslip/sdk-rust/commit/b9d9d6a0380c2b4e625104e23658a24a13e64aed))
* send each README to the docs in its own language ([17790a9](https://github.com/Checkslip/sdk-rust/commit/17790a9ed0456ba9b1e4833fd21e6c65a4a25586))

## [0.14.0](https://github.com/Checkslip/sdk-rust/compare/v0.13.0...v0.14.0) (2026-12-02)


### ⚠ BREAKING CHANGES

* Actor::id, ExportCreator::id and AuditEventsParams::actor_id are now Option<String> instead of Option<Uuid>. Code that parsed or compared them as a Uuid has to compare strings instead.
* Of the three, only Actor::id could not have been read successfully: it arrives inside an audit event, and those failed to decode. ExportCreator::id and AuditEventsParams::actor_id are a different case. An export a person asked for carries a UUID there, so EvidenceExport decoded and code reading it worked; actor_id is a filter you send, so passing a Uuid compiled and ran. Both of those have to change to strings now.

### Bug Fixes

* read the audit event list again: a single event whose actor is an API key stopped the whole list from being read ([b28f7a2](https://github.com/Checkslip/sdk-rust/commit/b28f7a24381915e6102f53c3ca868a46ff6bf272))

## [0.13.0](https://github.com/Checkslip/sdk-rust/compare/v0.12.1...v0.13.0) (2026-12-02)


### ⚠ BREAKING CHANGES

* `slips().get()`, `billing().orders().get()`, `billing().orders().sync()` and `billing().receipts().get()` now take `impl Display` instead of `Uuid`, so a `CHK-` or `ORD-` code, or a receipt's printed `RC-` number, can be passed as it is. A `Uuid` still goes in unchanged. What stops compiling is handing the id over as a bare `parse()` (with `unwrap()` or `?`): it can no longer tell which type to parse into (E0283). The compiler no longer checks the shape of an id, so a code meant for another endpoint now answers 404 instead of failing to compile. Name the type where you parse — `get(id.parse::<Uuid>()?)` — or bind it first (`let id: Uuid = s.parse()?;`), or pass the text as it came.

### Features

* take an id or its code, and carry every promised field ([82c5e4f](https://github.com/Checkslip/sdk-rust/commit/82c5e4f405574d6b4c00ac2e198155d696c15fdb))


### Bug Fixes

* say what account and account_masked hold on a wallet slip ([1f6c5bf](https://github.com/Checkslip/sdk-rust/commit/1f6c5bf03ff4bef71d0765e47434d1bc27088e3b))

## [0.12.1](https://github.com/Checkslip/sdk-rust/compare/v0.12.0...v0.12.1) (2026-12-02)


### Bug Fixes

* say what account holds on a wallet slip ([c4e7b88](https://github.com/Checkslip/sdk-rust/commit/c4e7b883017264c9db177c103b2ed19de62e5474))

## [0.12.0](https://github.com/Checkslip/sdk-rust/compare/v0.11.1...v0.12.0) (2026-12-02)


### ⚠ BREAKING CHANGES

* `Party.bank` and `SlipSummary.sender_bank` are now `Option<Bank>`. A transfer from a wallet has no bank, so the API sends null, and code that reads the bank without unwrapping no longer compiles. Check `kind` first — it can be `None` — and read `wallet` when `kind` is `WALLET`.

### Features

* accept wallet slips ([462cfea](https://github.com/Checkslip/sdk-rust/commit/462cfeac3835e6d9afe66777e6d422164a5de14b))

## [0.11.1](https://github.com/Checkslip/sdk-rust/compare/v0.11.0...v0.11.1) (2026-12-01)


### Miscellaneous Chores

* release 0.11.1 for the NOT_FOUND wording ([14d3fb7](https://github.com/Checkslip/sdk-rust/commit/14d3fb79c9333a75630a78bd0f4a59ff591420aa))

## [0.11.0](https://github.com/Checkslip/sdk-rust/compare/v0.10.0...v0.11.0) (2026-11-20)


### ⚠ BREAKING CHANGES

* ApiRequest::redactions, AuditEvent::redactions, AuditEvent::causation_id and the Redaction type are removed, and ApiRequest::latency_ms is new and required. Code that read the removed fields stops compiling; it was reading None every time, because the API has never sent them to a customer.

### Bug Fixes

* drop the fields the API does not send, and read the one it does ([4fbe757](https://github.com/Checkslip/sdk-rust/commit/4fbe757c2e178cd589d1c67814b059c78518747e))

## [0.10.0](https://github.com/Checkslip/sdk-rust/compare/v0.9.1...v0.10.0) (2026-11-20)


### Features

* carry the credit lots and the other fields the API already sends ([d577631](https://github.com/Checkslip/sdk-rust/commit/d577631efcfbd0689c98f4640f5ac13e196fcaf3))


### Bug Fixes

* decode the export manifest the API really sends ([833851c](https://github.com/Checkslip/sdk-rust/commit/833851cdc958e3f01fb2fd9e4c808de40a071b74))
* hand back a Retry-After this client will not wait out ([ec9d2a0](https://github.com/Checkslip/sdk-rust/commit/ec9d2a0d776574798cb6bc93af5f68d7246a5c86))
* `ExportManifest` now has the four fields the published API reference describes: `hash_algorithm` and `canonicalization` are gone, which the API never sent, and `record_count` is new. A READY evidence export could not be decoded at all before this.
* A 5xx that asks for longer than `max_retry_after` is returned at once instead of being retried on the client's own backoff, so this client no longer asks again sooner than the server allowed. It now answers like the JavaScript and Go clients.

## [0.9.1](https://github.com/Checkslip/sdk-rust/compare/v0.9.0...v0.9.1) (2026-11-20)


### Bug Fixes

* read a balance that carries no threshold_basis ([05a4a6d](https://github.com/Checkslip/sdk-rust/commit/05a4a6d63e4b8eb34fe618c43e9da53b435ddf73))
* `Balance::threshold_basis` is now `Option<ThresholdBasis>`. The API stopped sending the field to customers, so it is always `None`; code that read it as a value needs a match or `as_ref()`. Reading a balance at all was failing with `Error::Decode` before this.

## [0.9.0](https://github.com/Checkslip/sdk-rust/compare/v0.8.2...v0.9.0) (2026-11-20)


### Features

* read the reason a lookup has no definite answer ([af6bdb6](https://github.com/Checkslip/sdk-rust/commit/af6bdb6fb03013a86e44a56669a9518c9cb20488))

## [0.8.2](https://github.com/Checkslip/sdk-rust/compare/v0.8.1...v0.8.2) (2026-11-17)


### Documentation

Wording only; no code or behaviour changed in this release.

* The `Slip` struct is documented as the transfer record the banking system
  returned. This is the type the lookup hands back, and its doc is what
  docs.rs serves.
* Why it matters: a lookup is answered through the banking system's sources,
  so naming the bank that sent the money as the one acting reads as though
  Checkslip contacts that bank itself. That bank is still named where it
  belongs, as the holder of the record.

## [0.8.1](https://github.com/Checkslip/sdk-rust/compare/v0.8.0...v0.8.1) (2026-11-17)


### Documentation

Wording only; no code or behaviour changed in this release.

* Every sentence that says where a lookup is answered now says "the banking
  system", because that is how a transfer is read: through the banking
  system's sources, not over a direct line to the bank that sent the money.
  That bank is still named, but only as the holder of the record. Corrected in
  README and the crate docs on docs.rs.
* The sender and receiver names and the last 4 account digits were promised
  without conditions. Those fields can be `null`, and a receiver that is not a
  bank account has no bank or account at all, so the docs now say "as far as
  the bank shows them". Code that compares a name should allow for a missing
  one.

## [0.8.0](https://github.com/Checkslip/sdk-rust/compare/v0.7.0...v0.8.0) (2026-11-14)


### Features

* Order::vat, Package::price_total and the two other VAT fields ([29a814a](https://github.com/Checkslip/sdk-rust/commit/29a814a5b54b3b6bbf77947d51328dc87a497df4))

## [0.7.0](https://github.com/Checkslip/sdk-rust/compare/v0.6.1...v0.7.0) (2026-11-14)


### Features

* BillingInfo can be built with new() and one method per field ([9fa5fd9](https://github.com/Checkslip/sdk-rust/commit/9fa5fd912ef527b186bbbd62ff048db02978f5e1))
* day(2026, 11, 1) builds a day without importing time types ([a4d6442](https://github.com/Checkslip/sdk-rust/commit/a4d644263b4fb98e57f205526d2ed8936b646890))


### Bug Fixes

* **docs:** the crate docs no longer promise a recheck and a webhook ([c9e98bb](https://github.com/Checkslip/sdk-rust/commit/c9e98bb3663c745f4f6549fea674a26503065190))
* **docs:** the Thai quick start no longer matches on PENDING ([cbbb082](https://github.com/Checkslip/sdk-rust/commit/cbbb0829b40810cc9dcecfe372d3bfd1963ea372))
* **docs:** the webhook docs stop describing the cancelled recheck ([0c72eca](https://github.com/Checkslip/sdk-rust/commit/0c72eca80e53e977382c9d3d060acbe4f8b2dd11))

## [0.6.1](https://github.com/Checkslip/sdk-rust/compare/v0.6.0...v0.6.1) (2026-11-14)


### Bug Fixes

* **docs:** PENDING is not returned; you get a 503 UNAVAILABLE error ([129ff12](https://github.com/Checkslip/sdk-rust/commit/129ff1235f55486ef7cd52e76842150e8b0e97bb))
* **docs:** the README usage example compiles with checkslip alone ([45f4eea](https://github.com/Checkslip/sdk-rust/commit/45f4eeadff57e05769eb6be202d63c5b4f562c1a))

## [0.6.0](https://github.com/Checkslip/sdk-rust/compare/v0.5.0...v0.6.0) (2026-11-12)


### ⚠ BREAKING CHANGES

* the reason on a restored account's credit entry used to read back as CreditReason::Unknown("ACCOUNT_RESTORED"). It now reads back as CreditReason::AccountRestored, so an arm that matched the unknown string stops firing for it.

### Features

* a credit entry's reason can say ACCOUNT_RESTORED ([233960e](https://github.com/Checkslip/sdk-rust/commit/233960e9cdd89cde7421981605772149b7979446))

## [0.5.0](https://github.com/Checkslip/sdk-rust/compare/v0.4.1...v0.5.0) (2026-11-11)


### ⚠ BREAKING CHANGES

* a STAFF endpoint used to read back as DisabledReason::Unknown("STAFF"). It now reads back as DisabledReason::Staff, so an arm that matched the unknown string stops firing for it.

### Features

* disabled_reason can say STAFF ([1c2678f](https://github.com/Checkslip/sdk-rust/commit/1c2678ffbe11dcc7cfd1fa4ddd030e175ad87434))

## [0.4.1](https://github.com/Checkslip/sdk-rust/compare/v0.4.0...v0.4.1) (2026-11-10)


### ⚠ BREAKING CHANGES

* The minimum supported Rust version moves from 1.75 to 1.80, to pick up the fix for three OpenSSL advisories: RUSTSEC-2026-0474, RUSTSEC-2026-0476 and RUSTSEC-2026-0477. They concern the OpenSSL that the optional native-tls feature pulls in, and the functions they name are not reachable from this crate or the crates it pulls in, so this is about not shipping a flagged dependency rather than a vulnerability reachable in your build. Upgrading keeps your own cargo-deny or cargo audit from flagging this crate. This goes out as a patch, 0.4.1, even though moving the minimum is a break for anyone on an older toolchain. On Rust 1.75 you can stay on 0.4.0, which has the same API, but only with the default rustls-tls: with native-tls, 0.4.0 keeps the OpenSSL this release patches.

### Bug Fixes

* the minimum supported Rust version is 1.80, for a patched OpenSSL ([b68f5dc](https://github.com/Checkslip/sdk-rust/commit/b68f5dcb73b5d5e76b29487207d4fa8e551bfb71))

## [0.4.0](https://github.com/Checkslip/sdk-rust/compare/v0.3.1...v0.4.0) (2026-11-10)


### ⚠ BREAKING CHANGES

* ListSlipsParams::free_reason and SlipExportRequest::free_reason are Vec<CustomerFreeReason>, the nine reasons a customer can receive, instead of Vec<FreeReason>. PENDING, NO_CREDIT and HOLD_EXPIRED are not among them, so code that passes one of those no longer compiles. The reason a lookup reports back is unchanged: still FreeReason, including FreeReason::Unknown for a value this version does not know. Counts still take the filter and still ignore it, so nothing changes there.
* UsageCounts no longer has free_no_credit or free_hold_expired. Both had been returning 0 on every account before this release, and the API has now removed them from UsageCounts. Code that reads either one no longer compiles, so delete those reads. A lookup that was not charged, with no reason given, counts in free_other.

### Features

* the free_reason filter takes the reasons a customer receives ([07da17f](https://github.com/Checkslip/sdk-rust/commit/07da17f61cd3fb773bb7d517a487c9b521c8d9f5))
* UsageCounts no longer has free_no_credit or free_hold_expired ([4cf0c71](https://github.com/Checkslip/sdk-rust/commit/4cf0c71e8b460d80929b617e8330277342ff5d23))


### Bug Fixes

* **docs:** install with cargo add, not a pinned "0.2" ([33d1c51](https://github.com/Checkslip/sdk-rust/commit/33d1c516c06fa2ea1b68acd1fdc6979d754755d0))

## [0.3.1](https://github.com/Checkslip/sdk-rust/compare/v0.3.0...v0.3.1) (2026-11-10)


### Bug Fixes

* **docs:** say what an exhaustive match really needs ([7f0866f](https://github.com/Checkslip/sdk-rust/commit/7f0866fa3abebee3258280e95893ea624502265d))

## [0.3.0](https://github.com/Checkslip/sdk-rust/compare/v0.2.1...v0.3.0) (2026-11-09)


### ⚠ BREAKING CHANGES

* **audit:** the four request filters take a list instead of a single value. A call that passed one value now passes a list of one.

### Features

* **audit:** take several values per request filter ([b4d4f62](https://github.com/Checkslip/sdk-rust/commit/b4d4f62c2de8702ba8dea31606fac96abdd90f3f))

## [0.2.1](https://github.com/Checkslip/sdk-rust/compare/v0.2.0...v0.2.1) (2026-11-09)


### Bug Fixes

* **docs:** correct the install version and the Thai key wording ([0576788](https://github.com/Checkslip/sdk-rust/commit/0576788c253070a31acada894ed2f10db0229457))

## [0.2.0](https://github.com/Checkslip/sdk-rust/compare/v0.1.0...v0.2.0) (2026-11-09)


### ⚠ BREAKING CHANGES

* **usage:** free_no_credit and free_hold_expired are deprecated and will disappear. The API no longer counts either reason, so both are always 0 and both fields will be removed from the response. They are optional from this version, so code that reads them has to handle them being absent. The counts they used to carry are in free_other.

### Features

* **usage:** add free_other and retire two free counts ([2dddaaa](https://github.com/Checkslip/sdk-rust/commit/2dddaaa85ffc1558a7947c59643846120505a7f2))


### Bug Fixes

* **ci:** give the artifact step the tag it uses ([7f2e6bf](https://github.com/Checkslip/sdk-rust/commit/7f2e6bf76859e92bccbd540ec4da0d77acb13eb4))
* **ci:** send a User-Agent when asking crates.io about a version ([ab74da6](https://github.com/Checkslip/sdk-rust/commit/ab74da6743b11f32ef0c008dcd876b764a4c856a))

## 0.1.0 (2026-11-09)


### ⚠ BREAKING CHANGES

* **api:** nest resources to match the shared surface

### Features

* add the async Checkslip API client ([f58c792](https://github.com/Checkslip/sdk-rust/commit/f58c7928f3a95fcbf162e0d30a8fcf6776a3356d))


### Bug Fixes

* **ci:** bump the version constant and stop CI cancelling itself ([0517e1d](https://github.com/Checkslip/sdk-rust/commit/0517e1d8222467da597f9bfce0d81cf29af3f740))
* **ci:** call publish from the release job ([8bb84cb](https://github.com/Checkslip/sdk-rust/commit/8bb84cbbce2bec7fc63fa7e3e198ccc845408bad))
* **ci:** check the release pull request before it is merged ([76fac45](https://github.com/Checkslip/sdk-rust/commit/76fac451d8331684564028b1855c2ba5bacef47f))
* **ci:** publish through the release workflow, never directly ([14863ba](https://github.com/Checkslip/sdk-rust/commit/14863bacb1ffe4b8c7d64af91259ae77c6de577a))
* **ci:** stop the publish job waiting for itself ([95c898e](https://github.com/Checkslip/sdk-rust/commit/95c898e24cee0e600c7ed84fb1f40421db264f24))
* **deps:** record why RUSTSEC-2026-0009 does not apply ([d612c5c](https://github.com/Checkslip/sdk-rust/commit/d612c5ccf4c46d49bd9d18cb10723b1da6ca57b0))
* **webhooks:** gate verify behind the webhooks feature ([377234d](https://github.com/Checkslip/sdk-rust/commit/377234db96127abd269b63069db8058d90700536))


### Code Refactoring

* **api:** nest resources to match the shared surface ([c2384d2](https://github.com/Checkslip/sdk-rust/commit/c2384d22114c842ca6ac0eec0fb5368b1b0d33e6))

## [Unreleased]

## [0.1.0] - 2026-11-09

### Added

- Async `Client` and `ClientBuilder` on reqwest, with rustls by default and
  `native-tls` as an option.
- Slip lookups by QR text or by image (`multipart/form-data`), lookup history,
  counts and CSV exports.
- Billing (balance, ledger, packages, orders, receipts, billing info), usage
  and supported banks.
- Webhook endpoints (create, list, get, update, delete, recover, rotate secret,
  send test), deliveries (list, get, redeliver) and event types.
- Audit events, the API request log and evidence exports.
- `Error` with `Api`, `RateLimited`, `Http`, `Decode` and `InvalidArgument`
  variants, built from RFC 9457 problem responses.
- Retries with exponential backoff and jitter: 429 after `Retry-After`;
  network errors and 5xx only for idempotent methods or requests that carry
  an `Idempotency-Key`.
- An `Idempotency-Key` on every lookup, generated when you do not set one.
- `list_all` methods that follow `next_cursor` and return a `Stream`.
- `webhooks` feature: Standard Webhooks signature checks and typed
  `slip.checked` / `webhook.test` payloads.
- `blocking` feature: a blocking client for code without an async runtime.
- Forward compatible enums with an `Unknown(String)` variant.

[Unreleased]: https://github.com/Checkslip/sdk-rust/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Checkslip/sdk-rust/releases/tag/v0.1.0
