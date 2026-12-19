use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use super::common::{date_format, Channel};
use crate::query::{push_list, push_opt, push_time, Query};

string_enum! {
    /// Who did something.
    pub enum ActorType {
        /// A signed-in user.
        User = "USER",
        /// An API key.
        ApiKey = "API_KEY",
        /// The Checkslip assistant.
        Assistant = "ASSISTANT",
        /// Checkslip staff.
        Staff = "STAFF",
        /// Checkslip itself.
        System = "SYSTEM",
    }
}

string_enum! {
    /// Kind of audit event.
    pub enum AuditCategory {
        /// Credits or payments.
        Money = "MONEY",
        /// Sign-in and access.
        Access = "ACCESS",
        /// A change to account data.
        DataChange = "DATA_CHANGE",
        /// A read of sensitive data.
        SensitiveRead = "SENSITIVE_READ",
        /// A security event.
        Security = "SECURITY",
    }
}

string_enum! {
    /// How an audited action ended.
    pub enum AuditOutcome {
        /// It worked.
        Success = "SUCCESS",
        /// It failed.
        Failure = "FAILURE",
        /// It was not allowed.
        Denied = "DENIED",
    }
}

/// Who did an audited action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Actor {
    /// Kind of actor.
    #[serde(rename = "type")]
    pub actor_type: ActorType,
    /// Actor ID. Opaque: an API key's id is a short string rather than a
    /// UUID, so compare it or pass it on instead of parsing it.
    #[serde(default)]
    pub id: Option<String>,
    /// The user an assistant or staff member acted for.
    #[serde(default)]
    pub on_behalf_of_user_id: Option<Uuid>,
}

/// What an audited action touched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Target {
    /// Kind of thing, for example `api_key`.
    #[serde(rename = "type")]
    pub target_type: String,
    /// Its ID.
    pub id: String,
}

/// One entry in the account's audit log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditEvent {
    /// Event ID.
    pub event_id: Uuid,
    /// Kind of event.
    pub category: AuditCategory,
    /// How it ended.
    pub outcome: AuditOutcome,
    /// When it happened.
    #[serde(with = "time::serde::rfc3339")]
    pub occurred_at: OffsetDateTime,
    /// The API request that caused it.
    #[serde(default)]
    pub request_id: Option<Uuid>,
    /// Who did it.
    pub actor: Actor,
    /// Where it came from.
    pub channel: Channel,
    /// Dotted action name, for example `api_key.created`.
    pub action: String,
    /// What it touched.
    pub target: Target,
    /// State before, when recorded.
    #[serde(default)]
    pub before: Option<serde_json::Value>,
    /// State after, when recorded.
    #[serde(default)]
    pub after: Option<serde_json::Value>,
    /// Reason given.
    #[serde(default)]
    pub reason: Option<String>,
    /// The event this one undid.
    #[serde(default)]
    pub undo_of_event_id: Option<Uuid>,
}

/// Filters for [`Audit::events`](crate::resources::Audit::events).
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct AuditEventsParams {
    /// Start of the range.
    pub from: Option<OffsetDateTime>,
    /// End of the range.
    pub to: Option<OffsetDateTime>,
    /// Action, or a prefix ending in `.*`.
    pub action: Option<String>,
    /// Kind of actor.
    pub actor_type: Option<ActorType>,
    /// Actor ID, as [`Actor::id`] gives it.
    pub actor_id: Option<String>,
    /// Channel.
    pub channel: Option<Channel>,
    /// Kind of target.
    pub target_type: Option<String>,
    /// Target ID.
    pub target_id: Option<String>,
    /// Page size, 1 to 100.
    pub limit: Option<u32>,
    /// Cursor from a previous page.
    pub cursor: Option<String>,
}

impl AuditEventsParams {
    pub(crate) fn to_query(&self) -> Query {
        let mut q = Vec::new();
        push_time(&mut q, "from", self.from);
        push_time(&mut q, "to", self.to);
        push_opt(&mut q, "action", &self.action);
        push_opt(&mut q, "actor_type", &self.actor_type);
        push_opt(&mut q, "actor_id", &self.actor_id);
        push_opt(&mut q, "channel", &self.channel);
        push_opt(&mut q, "target_type", &self.target_type);
        push_opt(&mut q, "target_id", &self.target_id);
        push_opt(&mut q, "limit", &self.limit);
        push_opt(&mut q, "cursor", &self.cursor);
        q
    }
}

/// Request fingerprint: what the request was about, without personal data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Fingerprint {
    /// SHA-256 of the QR text.
    #[serde(default)]
    pub qr_sha256: Option<String>,
    /// Transaction reference.
    #[serde(default)]
    pub trans_ref: Option<String>,
}

/// One API request the account made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApiRequest {
    /// Request ID, the same as the `X-Request-Id` header.
    pub request_id: Uuid,
    /// When it arrived.
    #[serde(with = "time::serde::rfc3339")]
    pub received_at: OffsetDateTime,
    /// Where it came from.
    #[serde(default)]
    pub channel: Option<Channel>,
    /// HTTP method.
    pub method: String,
    /// Route template.
    pub route: String,
    /// Status it got.
    pub http_status: u16,
    /// How long this request took, from receiving it to answering it.
    pub latency_ms: u32,
    /// API key used.
    #[serde(default)]
    pub api_key_id: Option<String>,
    /// User, for web app requests.
    #[serde(default)]
    pub user_id: Option<Uuid>,
    /// Caller network range (/24 or /48).
    #[serde(default)]
    pub client_ip_prefix: Option<String>,
    /// Keyed hash of the full caller address.
    #[serde(default)]
    pub client_ip_hmac: Option<String>,
    /// Caller user agent.
    #[serde(default)]
    pub user_agent: Option<String>,
    /// Result code, for example `FOUND` or `NO_CREDIT`.
    #[serde(default)]
    pub outcome_code: Option<String>,
    /// What the request was about.
    #[serde(default)]
    pub fingerprint: Option<Fingerprint>,
}

/// Filters for [`Audit::requests`](crate::resources::Audit::requests).
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct ApiRequestsParams {
    /// Start of the range. The API defaults to the last 24 hours.
    pub from: Option<OffsetDateTime>,
    /// End of the range. At most 31 days after `from`.
    pub to: Option<OffsetDateTime>,
    /// Only these statuses. A record matches when it matches any one of
    /// them; the API allows at most 20.
    pub http_status: Vec<u16>,
    /// Only these result codes. At most 20.
    pub outcome_code: Vec<String>,
    /// Only these routes. At most 20.
    pub route: Vec<String>,
    /// Only these channels. At most 5.
    pub channel: Vec<Channel>,
    /// Only this API key.
    pub api_key_id: Option<String>,
    /// Only requests about this transaction reference.
    pub trans_ref: Option<String>,
    /// Only requests with this QR hash.
    pub qr_sha256: Option<String>,
    /// Page size, 1 to 100.
    pub limit: Option<u32>,
    /// Cursor from a previous page.
    pub cursor: Option<String>,
}

impl ApiRequestsParams {
    /// No filters.
    pub fn new() -> Self {
        Self::default()
    }

    /// Only requests in this time range.
    pub fn range(mut self, from: OffsetDateTime, to: OffsetDateTime) -> Self {
        self.from = Some(from);
        self.to = Some(to);
        self
    }

    /// Only requests that answered one of these statuses.
    pub fn http_status(mut self, statuses: impl IntoIterator<Item = u16>) -> Self {
        self.http_status = statuses.into_iter().collect();
        self
    }

    /// Only requests whose result is one of these codes.
    pub fn outcome_code<S: Into<String>>(mut self, codes: impl IntoIterator<Item = S>) -> Self {
        self.outcome_code = codes.into_iter().map(Into::into).collect();
        self
    }

    /// Only requests to one of these routes.
    pub fn route<S: Into<String>>(mut self, routes: impl IntoIterator<Item = S>) -> Self {
        self.route = routes.into_iter().map(Into::into).collect();
        self
    }

    /// Only requests that arrived through one of these channels.
    pub fn channel(mut self, channels: impl IntoIterator<Item = Channel>) -> Self {
        self.channel = channels.into_iter().collect();
        self
    }

    /// Only requests made with this API key.
    pub fn api_key_id(mut self, id: impl Into<String>) -> Self {
        self.api_key_id = Some(id.into());
        self
    }

    /// Only requests about this transaction reference.
    pub fn trans_ref(mut self, trans_ref: impl Into<String>) -> Self {
        self.trans_ref = Some(trans_ref.into());
        self
    }

    /// Only requests carrying this QR hash.
    pub fn qr_sha256(mut self, hash: impl Into<String>) -> Self {
        self.qr_sha256 = Some(hash.into());
        self
    }

    /// Sets the page size (1 to 100).
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Starts from this cursor.
    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub(crate) fn to_query(&self) -> Query {
        let mut q = Vec::new();
        push_time(&mut q, "from", self.from);
        push_time(&mut q, "to", self.to);
        push_list(&mut q, "http_status", &self.http_status);
        push_list(&mut q, "outcome_code", &self.outcome_code);
        push_list(&mut q, "route", &self.route);
        push_list(&mut q, "channel", &self.channel);
        push_opt(&mut q, "api_key_id", &self.api_key_id);
        push_opt(&mut q, "trans_ref", &self.trans_ref);
        push_opt(&mut q, "qr_sha256", &self.qr_sha256);
        push_opt(&mut q, "limit", &self.limit);
        push_opt(&mut q, "cursor", &self.cursor);
        q
    }
}

string_enum! {
    /// A record stream in an evidence export. An export takes only
    /// [`AuditStream::AuditEvents`].
    pub enum AuditStream {
        /// API requests. An evidence export does not take this one, and asking
        /// for it fails.
        #[deprecated(
            since = "0.19.1",
            note = "the API accepts only AUDIT_EVENTS; removed in the next breaking release"
        )]
        ApiRequests = "API_REQUESTS",
        /// Actions on the account, the one stream an evidence export takes.
        AuditEvents = "AUDIT_EVENTS",
    }
}

string_enum! {
    /// State of an evidence export.
    pub enum EvidenceExportStatus {
        /// Waiting its turn.
        Queued = "QUEUED",
        /// Being built.
        Running = "RUNNING",
        /// Ready to download.
        Ready = "READY",
        /// Could not be built; request a new file with a new
        /// `Idempotency-Key`.
        Failed = "FAILED",
        /// The file was deleted after `expires_at`; the manifest still shows,
        /// the file can no longer be downloaded.
        Expired = "EXPIRED",
    }
}

/// Body for [`AuditExports::create`](crate::resources::AuditExports::create).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct CreateEvidenceExport {
    /// The first UTC day of the range, included. It must be a closed day.
    #[serde(with = "date_format")]
    pub from_day: Date,
    /// The last UTC day of the range, included. It must be a closed day and
    /// not before `from_day`. A range is at most 31 days, counting both
    /// `from_day` and `to_day`; for a longer period, request several files.
    #[serde(with = "date_format")]
    pub to_day: Date,
    /// What the file holds. Today the only choice is the account activity
    /// (`AUDIT_EVENTS`); you may leave it out.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub streams: Vec<AuditStream>,
    /// Send it only when the request comes through the Checkslip assistant:
    /// the proof you get after confirming your password (action
    /// `AUDIT_EXPORT`). Other requests do not need it, and it is ignored
    /// there.
    ///
    /// A proof works once and only for `AUDIT_EXPORT`: sending the same proof
    /// again, or a proof made for another action, answers 403
    /// `STEP_UP_REQUIRED`, and you confirm your password again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_up_proof: Option<String>,
}

impl CreateEvidenceExport {
    /// Export days `from_day` to `to_day`, inclusive.
    pub fn new(from_day: Date, to_day: Date) -> Self {
        CreateEvidenceExport {
            from_day,
            to_day,
            streams: Vec::new(),
            step_up_proof: None,
        }
    }
}

/// Who asked for an export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExportCreator {
    /// Kind of actor.
    #[serde(rename = "type")]
    pub actor_type: ActorType,
    /// Who asked, as an opaque string: compare it as text, never parse it.
    /// For [`ActorType::User`] it is the user id. For
    /// [`ActorType::ApiKey`] it is the API key id as the web app shows it.
    /// For other types it is `None` or an opaque id.
    #[serde(default)]
    pub id: Option<String>,
}

/// Summary of an evidence export file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExportManifest {
    /// The version of the file layout. A new value means the lines of the
    /// file changed shape.
    pub format: String,
    /// The number of records in the file: the lines before the manifest line.
    pub record_count: u64,
    /// The SHA-256 of every file byte before the manifest line, to check that
    /// a download is whole and unchanged. The same value comes in the
    /// `Repr-Digest` header of the download.
    pub sha256: String,
    /// The size in bytes of the file before the manifest line (the same bytes
    /// the `sha256` covers).
    pub size_bytes: u64,
}

/// An audit evidence export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EvidenceExport {
    /// Export ID.
    pub export_id: Uuid,
    /// How far the file has got.
    ///
    /// - `QUEUED` = waiting its turn.
    /// - `RUNNING` = being built.
    /// - `READY` = ready to download.
    /// - `FAILED` = could not be built; request a new file with a new
    ///   `Idempotency-Key`.
    /// - `EXPIRED` = the file was deleted after `expires_at`; the manifest
    ///   still shows, the file can no longer be downloaded.
    pub status: EvidenceExportStatus,
    /// The first UTC day of the requested range, included.
    #[serde(with = "date_format")]
    pub from_day: Date,
    /// The last UTC day of the requested range, included.
    #[serde(with = "date_format")]
    pub to_day: Date,
    /// What the file holds. Today the only choice is the account activity
    /// (`AUDIT_EVENTS`).
    pub streams: Vec<AuditStream>,
    /// When the file was requested.
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// Who asked for it.
    #[serde(default)]
    pub created_by: Option<ExportCreator>,
    /// When the file was finished. `None` until it is `READY`, and stays
    /// `None` for a `FAILED` file.
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub ready_at: Option<OffsetDateTime>,
    /// The file is deleted after this time, while the manifest stays;
    /// download it before then. `None` until it is `READY`, and stays `None`
    /// for a `FAILED` file.
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub expires_at: Option<OffsetDateTime>,
    /// A summary of the file (record count, sha256 and size) to check that a
    /// download is whole. `None` until it is `READY`, and stays `None` for a
    /// `FAILED` file.
    #[serde(default)]
    pub manifest: Option<ExportManifest>,
}
