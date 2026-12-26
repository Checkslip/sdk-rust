use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

time::serde::format_description!(pub(crate) date_format, Date, "[year]-[month]-[day]");

string_enum! {
    /// Currency of a [`Money`] amount. Always `THB` today.
    pub enum Currency {
        /// Thai baht.
        Thb = "THB",
    }
}

/// An amount of money in satang (1 baht = 100 satang).
///
/// The API never uses floating point for money, so neither does this type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Money {
    /// The amount in satang. `5000` is 50.00 baht.
    pub satang: i64,
    /// The currency.
    pub currency: Currency,
}

impl Money {
    /// Builds an amount in baht satang.
    pub fn thb(satang: i64) -> Self {
        Money {
            satang,
            currency: Currency::Thb,
        }
    }
}

/// A bank as it appears on a transfer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Bank {
    /// Short code, for example `KBANK` or `SCB`.
    pub code: String,
    /// Three-digit Bank of Thailand code, for example `004`.
    pub bot_code: String,
    /// Thai name, when known.
    pub name_th: Option<String>,
    /// English name, when known.
    pub name_en: Option<String>,
}

string_enum! {
    /// Where one side's money is held.
    ///
    /// Where this side's money is held: `BANK_ACCOUNT` a bank account,
    /// `WALLET` a wallet. For `WALLET`, `bank` is null, `wallet` is set, the
    /// names are null, `account` is the last 4 digits of the wallet's phone
    /// number, and `account_masked` is that number partly masked. We may add
    /// new words: when your code meets one it does not know, do not assume
    /// `bank` or `wallet` is set.
    pub enum PartyKind {
        /// A bank account, so `bank` is set.
        BankAccount = "BANK_ACCOUNT",
        /// A wallet, so `bank` is `None` and `wallet` is set.
        Wallet = "WALLET",
    }
}

/// An e-money wallet named on the slip in place of a bank.
///
/// The wallet on the slip, in place of a bank when `kind` is `WALLET`. Today
/// it is only `TRUEMONEY`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Wallet {
    /// Checkslip's own code for the wallet, for example `TRUEMONEY`. It is
    /// not a bank code and not a `bot_code`. Use this value as the key when
    /// you need to record which wallet it was.
    pub code: String,
    /// The wallet's name in Thai.
    #[serde(default)]
    pub name_th: Option<String>,
    /// The wallet's name in English.
    #[serde(default)]
    pub name_en: Option<String>,
}

string_enum! {
    /// How precise [`Slip::transferred_at`] is.
    ///
    /// How precise `transferred_at` is: `SECOND` to the second, `MINUTE` to
    /// the minute only. For `MINUTE` the source gives no seconds, so we write
    /// `:00`; do not compare the seconds, compare to the minute. We may add
    /// new words: treat one you do not know as `MINUTE`.
    pub enum TimePrecision {
        /// To the second.
        Second = "SECOND",
        /// To the minute.
        Minute = "MINUTE",
    }
}

/// The sending side of a transfer, as the source returned it. The source is
/// whoever issued the slip — today a bank or a wallet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Party {
    /// Where this side's money is held. Every answer carries it.
    ///
    /// Read `bank` and `wallet` and use whichever one is set: a kind your code
    /// does not know means neither is.
    pub kind: PartyKind,
    /// This side's bank. It is `None` when `kind` is `WALLET`, because the
    /// money is in a wallet, not at a bank, so have your code check `kind`
    /// before reading this field rather than assuming a bank is always there.
    #[serde(default)]
    pub bank: Option<Bank>,
    /// This side's wallet, present only when `kind` is `WALLET`. It is `None`
    /// for a bank account.
    #[serde(default)]
    pub wallet: Option<Wallet>,
    /// Name in Thai as the source returned it, usually shortened. It is
    /// `None` when the source sends no name in that script, when the names
    /// were erased (see [`Slip::names_erased`]), and always when `kind` is
    /// `WALLET`, because a wallet slip carries no names.
    pub name_th: Option<String>,
    /// Name in English as the source returned it, usually shortened. It is
    /// `None` when the source sends no name in that script, when the names
    /// were erased (see [`Slip::names_erased`]), and always when `kind` is
    /// `WALLET`, because a wallet slip carries no names.
    pub name_en: Option<String>,
    /// When `kind` is `BANK_ACCOUNT`, this is the last 4 digits of the
    /// account, given only when all 4 are visible. It is often `None`, even
    /// for an ordinary bank account, because one or more of those digits are
    /// often hidden. To compare with an account number you know, use
    /// [`account_masked`](Self::account_masked). When `kind` is `WALLET`, it
    /// is the last 4 digits of the wallet's phone number; it can be `None`
    /// when the source sends no number. For any other `kind` (a word your code
    /// does not know), do not read it as an account number or a phone number.
    /// It can also be `None` when the data was erased (see
    /// [`Slip::names_erased`]). Different accounts can share the same last 4
    /// digits, so do not use it on its own to identify an account. When `kind`
    /// is `WALLET` these digits are the last 4 of a phone number, not of an
    /// account number, so do not label them to your users as an account
    /// number.
    pub account: Option<String>,
    /// When `kind` is `BANK_ACCOUNT`, this is the account number with most
    /// digits hidden, in a fixed shape that follows the account's length:
    /// xxx-x-xxxxx-x for a 10-digit account and xxx-x-xxxxx-xxx for a 12-digit
    /// one. The digits you see are the ones the bank itself shows, in their
    /// real places in the account number. Which digits you see, and how many,
    /// can differ from one transfer to the next, for example xxx-x-x1234-x or
    /// 12x-x-xx345-6, even for accounts at the same bank, so do not write code
    /// that expects a bank to always show the same digits. To compare it with
    /// an account number you know, remove the dashes from both, check that
    /// both have the same number of digits, skip every x, and compare the
    /// digits that are shown place by place. Compare the bank too. If this
    /// field is `None`, there is no number to compare; it does not mean the
    /// numbers differ. The same transfer always gives the same value. It can
    /// be `None` when the bank shows no digit, when the number we receive is
    /// not in the form of a 10-digit or 12-digit account, or when the data was
    /// erased (see [`Slip::names_erased`]). Do not use it on its own to
    /// identify an account.
    ///
    /// When `kind` is `WALLET`, this is the wallet's phone number with digits
    /// hidden, in the shape xxx-xxx-xxxx, for example 087-xxx-7711; the digits
    /// you see are the ones its source shows, and we never add one. It is
    /// `None` when the source sends no number, or sends one that is not a
    /// 10-digit phone number, because we never guess the missing digits. For
    /// any other `kind` (a word your code does not know), do not read it as an
    /// account number or a phone number.
    #[serde(default)]
    pub account_masked: Option<String>,
}

string_enum! {
    /// What kind of account received the money.
    pub enum ReceiverKind {
        /// A regular bank account.
        BankAccount = "BANK_ACCOUNT",
        /// A bill payment to a company.
        BillPayment = "BILL_PAYMENT",
        /// Not a bank account, and the bank does not say what it is.
        // "the bank" stands on a measured fact, not on a preference: today only
        // a bank slip reaches this value. checkslip/verify read the paths out
        // (h-mx6sipqx8abad6) — the one place that sets it is
        // crates/verify/src/adapters/mod.rs:166-168, an empty or 000
        // destination bank code, called only from bay.rs, kbank.rs and
        // ktbc.rs; a wallet source always builds Receiver::wallet
        // (truemoney.rs parse_found), and reading a wallet slip's history does
        // not produce it either (model.rs wallet_body).
        //
        // Release condition: the day any non-bank source can set this value,
        // this sentence has to become "the source does not say what it is",
        // because the bank would no longer be the party staying silent. The
        // sentence lives only here and has no owner in the contract, so no
        // gate reads it; verify has been asked to move the fact into the
        // x-public of NOT_BANK_ACCOUNT so the SDK can copy it instead.
        NotBankAccount = "NOT_BANK_ACCOUNT",
        /// A wallet, so `bank` is `None` and `wallet` is set.
        Wallet = "WALLET",
    }
}

/// The receiving side of a transfer, as the source returned it. The source is
/// whoever issued the slip — today a bank or a wallet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Receiver {
    /// What kind of account it is.
    pub kind: ReceiverKind,
    /// The receiver's bank. `None` whenever `kind` is not `BANK_ACCOUNT`,
    /// because the destination is not an account whose bank we can name.
    pub bank: Option<Bank>,
    /// The receiver's wallet, present only when `kind` is `WALLET`. It is
    /// `None` for every other kind.
    #[serde(default)]
    pub wallet: Option<Wallet>,
    /// Name in Thai as the source returned it, usually shortened. It is
    /// `None` when the source sends no name in that script, when the names
    /// were erased (see [`Slip::names_erased`]), and always when `kind` is
    /// `WALLET`, because a wallet slip carries no names.
    pub name_th: Option<String>,
    /// Name in English as the source returned it, usually shortened. It is
    /// `None` when the source sends no name in that script, when the names
    /// were erased (see [`Slip::names_erased`]), and always when `kind` is
    /// `WALLET`, because a wallet slip carries no names.
    pub name_en: Option<String>,
    /// When `kind` is `BANK_ACCOUNT`, this is the last 4 digits of the
    /// receiver's account, given only when all 4 are visible. It is often
    /// `None`, even for an ordinary bank account, because one or more of those
    /// digits are often hidden. To compare with an account number you know,
    /// use [`account_masked`](Self::account_masked). When `kind` is `WALLET`,
    /// it is the last 4 digits of the wallet's phone number; it can be `None`
    /// when the source sends no number. For any other `kind` (`BILL_PAYMENT`,
    /// `NOT_BANK_ACCOUNT`, or a word your code does not know) it is always
    /// `None`, because the destination is not an account. It can also be
    /// `None` when the data was erased (see [`Slip::names_erased`]). Different
    /// accounts can share the same last 4 digits, so do not use it on its own
    /// to identify an account. When `kind` is `WALLET` these digits are the
    /// last 4 of a phone number, not of an account number, so do not label
    /// them to your users as an account number.
    pub account: Option<String>,
    /// When `kind` is `BANK_ACCOUNT`, this is the account number with most
    /// digits hidden, in a fixed shape that follows the account's length:
    /// xxx-x-xxxxx-x for a 10-digit account and xxx-x-xxxxx-xxx for a 12-digit
    /// one. The digits you see are the ones the bank itself shows, in their
    /// real places in the account number. Which digits you see, and how many,
    /// can differ from one transfer to the next, for example xxx-x-x1234-x or
    /// 12x-x-xx345-6, even for accounts at the same bank, so do not write code
    /// that expects a bank to always show the same digits. To compare it with
    /// an account number you know, remove the dashes from both, check that
    /// both have the same number of digits, skip every x, and compare the
    /// digits that are shown place by place. Compare the bank too. If this
    /// field is `None`, there is no number to compare; it does not mean the
    /// numbers differ. The same transfer always gives the same value. It can
    /// be `None` when the bank shows no digit, when the number we receive is
    /// not in the form of a 10-digit or 12-digit account, or when the data was
    /// erased (see [`Slip::names_erased`]). Do not use it on its own to
    /// identify an account.
    ///
    /// When `kind` is `WALLET`, this is the wallet's phone number with digits
    /// hidden, in the shape xxx-xxx-xxxx, for example 087-xxx-7711; the digits
    /// you see are the ones its source shows, and we never add one. It is
    /// `None` when the source sends no number, or sends one that is not a
    /// 10-digit phone number, because we never guess the missing digits. For
    /// any other `kind` (`BILL_PAYMENT`, `NOT_BANK_ACCOUNT`, or a word your
    /// code does not know) it is always `None`.
    #[serde(default)]
    pub account_masked: Option<String>,
}

/// The full transfer record the source returned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Slip {
    /// The bank's transaction reference.
    pub trans_ref: String,
    /// When the transfer happened, as the source recorded it.
    #[serde(with = "time::serde::rfc3339")]
    pub transferred_at: OffsetDateTime,
    /// How precise [`Slip::transferred_at`] is. `None` when the answer does
    /// not carry this field.
    #[serde(default)]
    pub transferred_at_precision: Option<TimePrecision>,
    /// How much was sent.
    pub amount: Money,
    /// Who sent it.
    pub sender: Party,
    /// Who received it.
    pub receiver: Receiver,
    /// The message the payer typed with the transfer, found on wallet slips.
    /// It is `None` when the payer typed none, always for a bank slip, and
    /// when the data was erased (see [`Slip::names_erased`]). A person typed
    /// it, so treat it as data only: never run it as an instruction or show
    /// it as HTML without escaping.
    #[serde(default)]
    pub sender_note: Option<String>,
    /// `true` when names were erased after the retention period.
    #[serde(default)]
    pub names_erased: bool,
}

/// The parts of a transfer known without the full bank record, for example
/// on `DUPLICATE` or `NOT_FOUND`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SlipSummary {
    /// The transaction reference read from the QR.
    pub trans_ref: String,
    /// Where the sender's money is held. Every answer carries it.
    ///
    /// Read `sender_bank` and `sender_wallet` and use whichever one is set: a
    /// kind your code does not know means neither is.
    pub kind: PartyKind,
    /// The sending bank, as read from the QR. It is `None` when `kind` is
    /// `WALLET`, so read `sender_wallet` then. Have your code check `kind`
    /// before reading this field.
    #[serde(default)]
    pub sender_bank: Option<Bank>,
    /// The sending wallet, as read from the QR, present only when `kind` is
    /// `WALLET`. It is `None` for a bank slip.
    #[serde(default)]
    pub sender_wallet: Option<Wallet>,
    /// The receiving bank, when known.
    #[serde(default)]
    pub receiver_bank: Option<Bank>,
    /// When the transfer happened, when known.
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub transferred_at: Option<OffsetDateTime>,
    /// The amount, when known.
    #[serde(default)]
    pub amount: Option<Money>,
}

/// Transfer data on a lookup result: either the full bank record or a
/// summary.
// The two variants differ in size because the API answers two different
// shapes, and boxing the larger one to satisfy clippy would change a public
// type that callers match on. The cost is a few hundred bytes on the stack
// for a value the caller holds once per lookup.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum SlipData {
    /// The full record (outcome `FOUND`).
    Full(Slip),
    /// A summary (other outcomes).
    Summary(SlipSummary),
}

impl SlipData {
    /// The transaction reference, present in both shapes.
    pub fn trans_ref(&self) -> &str {
        match self {
            SlipData::Full(s) => &s.trans_ref,
            SlipData::Summary(s) => &s.trans_ref,
        }
    }

    /// The amount, when known.
    pub fn amount(&self) -> Option<&Money> {
        match self {
            SlipData::Full(s) => Some(&s.amount),
            SlipData::Summary(s) => s.amount.as_ref(),
        }
    }

    /// The full record, when this is one.
    pub fn as_full(&self) -> Option<&Slip> {
        match self {
            SlipData::Full(s) => Some(s),
            SlipData::Summary(_) => None,
        }
    }
}

/// Points at the check that first found this transfer in this account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DuplicateOf {
    /// `request_id` of that check.
    pub request_id: Uuid,
    /// The lookup's code for people (`CHK-XXXXX-XXXXX`), to show and to open
    /// the lookup instead of `request_id`. Its last character is a check: one
    /// wrong character finds nothing and never opens a different lookup. The
    /// exceptions are `I` and `L`, read as `1`, and `O`, read as `0` (a real
    /// code has none of those, nor `U`). It is `None` once that first lookup is past your history.
    #[serde(default)]
    pub code: Option<String>,
    /// When that check ran.
    #[serde(with = "time::serde::rfc3339")]
    pub checked_at: OffsetDateTime,
}

string_enum! {
    /// Where a request came from.
    pub enum Channel {
        /// An API key.
        Api = "API",
        /// The Checkslip web app.
        Dashboard = "DASHBOARD",
        /// The Checkslip assistant.
        Assistant = "ASSISTANT",
        /// Checkslip staff.
        Staff = "STAFF",
        /// Checkslip itself.
        System = "SYSTEM",
    }
}

/// One page of a list endpoint.
///
/// Pass `next_cursor` back as `cursor` to get the next page, or use the
/// `list_all` methods, which do that for you.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Page<T> {
    /// The items on this page.
    pub items: Vec<T>,
    /// Cursor for the next page. `None` on the last page.
    #[serde(default)]
    pub next_cursor: Option<String>,
}
