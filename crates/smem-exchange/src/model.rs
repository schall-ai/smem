use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
pub const NATIVE_ROUNDTRIP_CAPABILITY: &str = "native-roundtrip/1";
pub const FORMAT: &str = "smem.exchange/1";
pub const CAPABILITIES: &[&str] = &[
    "identity/1",
    "content/1",
    "history/1",
    "provenance/1",
    "graph/1",
    "attachments/1",
    "embeddings/1",
    "extensions/1",
];

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Identity {
    pub namespace: String,
    pub scope: String,
    pub id: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Value {
    Null,
    Bool(bool),
    Integer(String),
    Decimal(String),
    Float64(String),
    Text(String),
    Binary(String),
    Array(Vec<Value>),
    Object(BTreeMap<String, Value>),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Conversation,
    Message,
    Memory,
    Document,
    Attachment,
    Project,
    Task,
    Person,
    Organization,
    Entity,
    Event,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Raw {
    pub media_type: String,
    pub sha256: String,
    pub base64: String,
}
impl Raw {
    pub fn new(media_type: &str, bytes: &[u8]) -> Self {
        use base64::Engine;
        Self {
            media_type: media_type.into(),
            sha256: crate::sha256(bytes),
            base64: base64::engine::general_purpose::STANDARD.encode(bytes),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub source: Identity,
    pub revision: Option<String>,
    pub locator: String,
    pub unresolved: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timestamp {
    pub value: Value,
    pub unit: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Revision {
    pub id: String,
    pub original: Option<Raw>,
    pub text: Option<String>,
    pub data: Option<Value>,
    pub times: BTreeMap<String, Timestamp>,
    pub provenance: Vec<Evidence>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Object {
    pub id: Identity,
    pub kind: Kind,
    pub title: String,
    pub current: String,
    pub revisions: Vec<Revision>,
    pub fields: BTreeMap<String, Value>,
    pub attachments: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relation {
    pub id: Identity,
    pub from: Identity,
    pub to: Identity,
    pub predicate: String,
    pub data: Value,
    pub evidence: Vec<Evidence>,
    pub unresolved: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attachment {
    pub sha256: String,
    pub media_type: String,
    pub bytes: u64,
    pub data: Option<String>,
    pub external: Option<String>,
    pub omitted: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Embedding {
    pub subject: Identity,
    pub revision: String,
    pub segment: String,
    pub model: String,
    pub model_digest: String,
    pub preprocessing: String,
    pub dimension: u32,
    pub encoding: String,
    pub base64: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Extension {
    pub namespace: String,
    pub required: bool,
    pub raw: Raw,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    pub namespace: String,
    pub scope: String,
    pub complete: bool,
    pub deletion_semantics: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bundle {
    pub format: String,
    pub version: u32,
    pub required: Vec<String>,
    pub scopes: Vec<Scope>,
    pub objects: Vec<Object>,
    pub relations: Vec<Relation>,
    pub attachments: Vec<Attachment>,
    pub embeddings: Vec<Embedding>,
    pub extensions: Vec<Extension>,
}
impl Default for Bundle {
    fn default() -> Self {
        Self {
            format: FORMAT.into(),
            version: 1,
            required: vec!["identity/1".into(), "content/1".into()],
            scopes: vec![],
            objects: vec![],
            relations: vec![],
            attachments: vec![],
            embeddings: vec![],
            extensions: vec![],
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Preserved,
    Transformed,
    Omitted,
    Unsupported,
    Quarantined,
    Unresolved,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Notice {
    pub object: Option<Identity>,
    pub component: String,
    pub outcome: Outcome,
    pub code: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub adapter: String,
    pub version: u32,
    pub source_sha256: String,
    pub model_sha256: String,
    pub lossless: bool,
    pub objects: usize,
    pub relations: usize,
    pub notices: Vec<Notice>,
}
#[derive(Clone)]
pub struct Limits {
    pub input_bytes: usize,
    pub decoded_bytes: usize,
    pub objects: usize,
    pub relations: usize,
    pub nodes: usize,
    pub depth: usize,
    pub string_bytes: usize,
    pub duration: Duration,
    pub cancel: Arc<AtomicBool>,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            input_bytes: 64 * 1024 * 1024,
            decoded_bytes: 64 * 1024 * 1024,
            objects: 100_000,
            relations: 200_000,
            nodes: 1_000_000,
            depth: 32,
            string_bytes: 8 * 1024 * 1024,
            duration: Duration::from_secs(120),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}
impl Limits {
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Release);
    }
    pub fn check(&self, start: Instant) -> Result<()> {
        ensure!(!self.cancel.load(Ordering::Acquire), "EXCHANGE_CANCELLED");
        ensure!(start.elapsed() < self.duration, "EXCHANGE_DEADLINE");
        Ok(())
    }
}
