//! Typed inert shapes derived from the pinned MacPaw Portable Memory schemas.
//! Source: f341f0703d739edfdf94eba58e66a4cc7c925df7 (MIT, MacPaw Way Ltd.).
//! Original license and schemas retained under integrations/open-smem/profiles.
use super::*;
#[derive(Clone, Debug)]
pub struct Category {
    pub field_name: String,
    pub field_description: String,
    pub extensions: BTreeMap<String, Value>,
}
impl Category {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_name: required(&mut o, "name", string)?,
            field_description: required(&mut o, "description", string)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Chunk {
    pub field_id: String,
    pub field_resource_id: String,
    pub field_position: ExactNumber,
    pub field_text: String,
    pub field_sensitivity: String,
    pub field_context_prefix: Presence<String>,
    pub extensions: BTreeMap<String, Value>,
}
impl Chunk {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_id: required(&mut o, "id", string)?,
            field_resource_id: required(&mut o, "resourceID", string)?,
            field_position: required(&mut o, "position", natural)?,
            field_text: required(&mut o, "text", string)?,
            field_sensitivity: required(&mut o, "sensitivity", string)?,
            field_context_prefix: optional(&mut o, "contextPrefix", true, string)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Community {
    pub field_id: String,
    pub field_label: String,
    pub field_summary: String,
    pub field_member_entity_i_ds: Vec<String>,
    pub extensions: BTreeMap<String, Value>,
}
impl Community {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_id: required(&mut o, "id", string)?,
            field_label: required(&mut o, "label", string)?,
            field_summary: required(&mut o, "summary", string)?,
            field_member_entity_i_ds: required(&mut o, "memberEntityIDs", strings)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Context {
    pub field_id: String,
    pub field_label: String,
    pub field_parent_id: Presence<String>,
    pub field_archived: bool,
    pub field_created_at: String,
    pub extensions: BTreeMap<String, Value>,
}
impl Context {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_id: required(&mut o, "id", string)?,
            field_label: required(&mut o, "label", string)?,
            field_parent_id: optional(&mut o, "parentID", true, string)?,
            field_archived: required(&mut o, "archived", boolean)?,
            field_created_at: required(&mut o, "createdAt", utc)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Core {
    pub field_id: String,
    pub field_content: String,
    pub field_char_budget: ExactNumber,
    pub field_version: ExactNumber,
    pub extensions: BTreeMap<String, Value>,
}
impl Core {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_id: required(&mut o, "id", string)?,
            field_content: required(&mut o, "content", string)?,
            field_char_budget: required(&mut o, "charBudget", natural)?,
            field_version: required(&mut o, "version", natural)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Edge {
    pub field_id: String,
    pub field_src_entity_id: String,
    pub field_dst_entity_id: String,
    pub field_edge_type: String,
    pub field_t_valid_from: String,
    pub field_t_valid_to: Presence<String>,
    pub field_ingestion_time: String,
    pub field_confidence: ExactNumber,
    pub field_evidence_episode_i_ds: Vec<String>,
    pub field_superseded_by: Presence<String>,
    pub extensions: BTreeMap<String, Value>,
}
impl Edge {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_id: required(&mut o, "id", string)?,
            field_src_entity_id: required(&mut o, "srcEntityID", string)?,
            field_dst_entity_id: required(&mut o, "dstEntityID", string)?,
            field_edge_type: required(&mut o, "edgeType", string)?,
            field_t_valid_from: required(&mut o, "tValidFrom", utc)?,
            field_t_valid_to: optional(&mut o, "tValidTo", true, utc)?,
            field_ingestion_time: required(&mut o, "ingestionTime", utc)?,
            field_confidence: required(&mut o, "confidence", number)?,
            field_evidence_episode_i_ds: required(&mut o, "evidenceEpisodeIDs", strings)?,
            field_superseded_by: optional(&mut o, "supersededBy", true, string)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Entity {
    pub field_id: String,
    pub field_type: String,
    pub field_canonical_name: String,
    pub field_aliases: Vec<String>,
    pub field_summary: String,
    pub field_sensitivity: String,
    pub field_updated_at: String,
    pub extensions: BTreeMap<String, Value>,
}
impl Entity {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_id: required(&mut o, "id", string)?,
            field_type: required(&mut o, "type", string)?,
            field_canonical_name: required(&mut o, "canonicalName", string)?,
            field_aliases: required(&mut o, "aliases", strings)?,
            field_summary: required(&mut o, "summary", string)?,
            field_sensitivity: required(&mut o, "sensitivity", string)?,
            field_updated_at: required(&mut o, "updatedAt", utc)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Episode {
    pub field_id: String,
    pub field_event_time: String,
    pub field_mention_time: String,
    pub field_ingestion_time: String,
    pub field_source_type: String,
    pub field_source_id: Presence<String>,
    pub field_actors: Vec<String>,
    pub field_summary: String,
    pub field_details: String,
    pub field_sensitivity: String,
    pub field_deleted_at: Presence<String>,
    pub field_metadata: BTreeMap<String, String>,
    pub field_context_id: Presence<String>,
    pub field_categories: Vec<String>,
    pub field_importance: ExactNumber,
    pub field_confidence: ExactNumber,
    pub field_lifecycle_state: String,
    pub field_extraction_state: String,
    pub field_last_accessed: Presence<String>,
    pub field_access_count: ExactNumber,
    pub field_pinned: bool,
    pub field_expiration_date: Presence<String>,
    pub field_vault_refs: Vec<String>,
    pub field_speaker: Presence<String>,
    pub extensions: BTreeMap<String, Value>,
}
impl Episode {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_id: required(&mut o, "id", string)?,
            field_event_time: required(&mut o, "eventTime", utc)?,
            field_mention_time: required(&mut o, "mentionTime", utc)?,
            field_ingestion_time: required(&mut o, "ingestionTime", utc)?,
            field_source_type: required(&mut o, "sourceType", string)?,
            field_source_id: optional(&mut o, "sourceID", true, string)?,
            field_actors: required(&mut o, "actors", strings)?,
            field_summary: required(&mut o, "summary", string)?,
            field_details: required(&mut o, "details", string)?,
            field_sensitivity: required(&mut o, "sensitivity", string)?,
            field_deleted_at: optional(&mut o, "deletedAt", true, utc)?,
            field_metadata: required(&mut o, "metadata", string_map)?,
            field_context_id: optional(&mut o, "contextID", true, string)?,
            field_categories: required(&mut o, "categories", strings)?,
            field_importance: required(&mut o, "importance", number)?,
            field_confidence: required(&mut o, "confidence", number)?,
            field_lifecycle_state: required(&mut o, "lifecycleState", string)?,
            field_extraction_state: required(&mut o, "extractionState", string)?,
            field_last_accessed: optional(&mut o, "lastAccessed", true, utc)?,
            field_access_count: required(&mut o, "accessCount", natural)?,
            field_pinned: required(&mut o, "pinned", boolean)?,
            field_expiration_date: optional(&mut o, "expirationDate", true, utc)?,
            field_vault_refs: required(&mut o, "vaultRefs", strings)?,
            field_speaker: optional(&mut o, "speaker", true, string)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct EpisodeLink {
    pub field_src_episode_id: String,
    pub field_dst_episode_id: String,
    pub field_link_type: String,
    pub field_weight: ExactNumber,
    pub extensions: BTreeMap<String, Value>,
}
impl EpisodeLink {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_src_episode_id: required(&mut o, "srcEpisodeID", string)?,
            field_dst_episode_id: required(&mut o, "dstEpisodeID", string)?,
            field_link_type: required(&mut o, "linkType", string)?,
            field_weight: required(&mut o, "weight", number)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Fact {
    pub field_id: String,
    pub field_episode_id: String,
    pub field_subject: String,
    pub field_predicate: String,
    pub field_object: String,
    pub field_text: String,
    pub field_event_time: Presence<String>,
    pub field_t_valid_from: String,
    pub field_t_valid_to: Presence<String>,
    pub field_superseded_by: Presence<String>,
    pub field_confidence: ExactNumber,
    pub field_importance: ExactNumber,
    pub field_speaker: Presence<String>,
    pub field_reconciled_at: Presence<String>,
    pub field_last_reinforced_at: Presence<String>,
    pub field_pruned_at: Presence<String>,
    pub field_created_at: String,
    pub extensions: BTreeMap<String, Value>,
}
impl Fact {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_id: required(&mut o, "id", string)?,
            field_episode_id: required(&mut o, "episodeID", string)?,
            field_subject: required(&mut o, "subject", string)?,
            field_predicate: required(&mut o, "predicate", string)?,
            field_object: required(&mut o, "object", string)?,
            field_text: required(&mut o, "text", string)?,
            field_event_time: optional(&mut o, "eventTime", true, utc)?,
            field_t_valid_from: required(&mut o, "tValidFrom", utc)?,
            field_t_valid_to: optional(&mut o, "tValidTo", true, utc)?,
            field_superseded_by: optional(&mut o, "supersededBy", true, string)?,
            field_confidence: required(&mut o, "confidence", number)?,
            field_importance: required(&mut o, "importance", number)?,
            field_speaker: optional(&mut o, "speaker", true, string)?,
            field_reconciled_at: optional(&mut o, "reconciledAt", true, utc)?,
            field_last_reinforced_at: optional(&mut o, "lastReinforcedAt", true, utc)?,
            field_pruned_at: optional(&mut o, "prunedAt", true, utc)?,
            field_created_at: required(&mut o, "createdAt", utc)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct FactLink {
    pub field_src_fact_id: String,
    pub field_dst_fact_id: String,
    pub field_link_type: String,
    pub field_created_at: String,
    pub extensions: BTreeMap<String, Value>,
}
impl FactLink {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_src_fact_id: required(&mut o, "srcFactID", string)?,
            field_dst_fact_id: required(&mut o, "dstFactID", string)?,
            field_link_type: required(&mut o, "linkType", string)?,
            field_created_at: required(&mut o, "createdAt", utc)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Log {
    pub field_ts: String,
    pub field_actor: String,
    pub field_op: String,
    pub field_target_id: String,
    pub field_reason: Presence<String>,
    pub extensions: BTreeMap<String, Value>,
}
impl Log {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_ts: required(&mut o, "ts", utc)?,
            field_actor: required(&mut o, "actor", string)?,
            field_op: required(&mut o, "op", string)?,
            field_target_id: required(&mut o, "targetID", string)?,
            field_reason: optional(&mut o, "reason", true, string)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Manifest {
    pub field_format: String,
    pub field_generator: String,
    pub field_conformance_level: String,
    pub field_created_at: String,
    pub field_export_mode: String,
    pub field_since: Presence<String>,
    pub field_spec_url: Presence<String>,
    pub field_coverage: Presence<Coverage>,
    pub field_scopes: Presence<Vec<String>>,
    pub field_bundle_digest: Presence<String>,
    pub field_schema_version: ExactNumber,
    pub field_embedding_model: String,
    pub field_embedding_dim: ExactNumber,
    pub field_embeddings_included: bool,
    pub field_capabilities: Vec<String>,
    pub field_counts: BTreeMap<String, ExactNumber>,
    pub field_files: Vec<FileEntry>,
    pub extensions: BTreeMap<String, Value>,
}
impl Manifest {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_format: required(&mut o, "format", string)?,
            field_generator: required(&mut o, "generator", string)?,
            field_conformance_level: required(&mut o, "conformanceLevel", string)?,
            field_created_at: required(&mut o, "createdAt", utc)?,
            field_export_mode: required(&mut o, "exportMode", string)?,
            field_since: optional(&mut o, "since", false, utc)?,
            field_spec_url: optional(&mut o, "specURL", false, string)?,
            field_coverage: optional(&mut o, "coverage", false, Coverage::decode)?,
            field_scopes: optional(&mut o, "scopes", false, strings)?,
            field_bundle_digest: optional(&mut o, "bundleDigest", false, string)?,
            field_schema_version: required(&mut o, "schemaVersion", integer)?,
            field_embedding_model: required(&mut o, "embeddingModel", string)?,
            field_embedding_dim: required(&mut o, "embeddingDim", natural)?,
            field_embeddings_included: required(&mut o, "embeddingsIncluded", boolean)?,
            field_capabilities: required(&mut o, "capabilities", strings)?,
            field_counts: required(&mut o, "counts", natural_map)?,
            field_files: required(&mut o, "files", file_entries)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Preference {
    pub field_key: String,
    pub field_value: String,
    pub extensions: BTreeMap<String, Value>,
}
impl Preference {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_key: required(&mut o, "key", string)?,
            field_value: required(&mut o, "value", string)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Procedure {
    pub field_id: String,
    pub field_name: String,
    pub field_trigger_pattern: String,
    pub field_steps: Vec<String>,
    pub field_success_count: ExactNumber,
    pub field_failure_count: ExactNumber,
    pub field_last_used: Presence<String>,
    pub field_enabled: bool,
    pub extensions: BTreeMap<String, Value>,
}
impl Procedure {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_id: required(&mut o, "id", string)?,
            field_name: required(&mut o, "name", string)?,
            field_trigger_pattern: required(&mut o, "triggerPattern", string)?,
            field_steps: required(&mut o, "steps", strings)?,
            field_success_count: required(&mut o, "successCount", natural)?,
            field_failure_count: required(&mut o, "failureCount", natural)?,
            field_last_used: optional(&mut o, "lastUsed", true, utc)?,
            field_enabled: required(&mut o, "enabled", boolean)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Resource {
    pub field_id: String,
    pub field_uri: String,
    pub field_mime_type: String,
    pub field_content_hash: String,
    pub field_title: String,
    pub field_summary: String,
    pub field_created: String,
    pub field_modified: String,
    pub extensions: BTreeMap<String, Value>,
}
impl Resource {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_id: required(&mut o, "id", string)?,
            field_uri: required(&mut o, "uri", string)?,
            field_mime_type: required(&mut o, "mimeType", string)?,
            field_content_hash: required(&mut o, "contentHash", string)?,
            field_title: required(&mut o, "title", string)?,
            field_summary: required(&mut o, "summary", string)?,
            field_created: required(&mut o, "created", utc)?,
            field_modified: required(&mut o, "modified", utc)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct SecretRef {
    pub field_id: String,
    pub field_label: String,
    pub field_sensitivity: String,
    pub field_category: String,
    pub field_preview: String,
    pub field_encryption_metadata: String,
    pub field_created_at: String,
    pub field_last_accessed: Presence<String>,
    pub extensions: BTreeMap<String, Value>,
}
impl SecretRef {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_id: required(&mut o, "id", string)?,
            field_label: required(&mut o, "label", string)?,
            field_sensitivity: required(&mut o, "sensitivity", string)?,
            field_category: required(&mut o, "category", string)?,
            field_preview: required(&mut o, "preview", string)?,
            field_encryption_metadata: required(&mut o, "encryptionMetadata", string)?,
            field_created_at: required(&mut o, "createdAt", utc)?,
            field_last_accessed: optional(&mut o, "lastAccessed", true, utc)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Tombstone {
    pub field_id: String,
    pub field_op: String,
    pub field_target_kind: String,
    pub field_target_id: String,
    pub field_deleted_at: String,
    pub field_reason: Presence<String>,
    pub field_actor: String,
    pub field_derived: Derived,
    pub field_signature: Presence<String>,
    pub extensions: BTreeMap<String, Value>,
}
impl Tombstone {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_id: required(&mut o, "id", string)?,
            field_op: required(&mut o, "op", string)?,
            field_target_kind: required(&mut o, "targetKind", string)?,
            field_target_id: required(&mut o, "targetID", string)?,
            field_deleted_at: required(&mut o, "deletedAt", utc)?,
            field_reason: optional(&mut o, "reason", true, string)?,
            field_actor: required(&mut o, "actor", string)?,
            field_derived: required(&mut o, "derived", Derived::decode)?,
            field_signature: optional(&mut o, "signature", true, string)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Derived {
    pub field_sentence_i_ds: Vec<String>,
    pub field_fact_i_ds: Vec<String>,
    pub field_edge_i_ds: Vec<String>,
    pub field_entity_i_ds: Vec<String>,
    pub field_chunk_i_ds: Vec<String>,
    pub field_episode_link_count: ExactNumber,
    pub field_embedding_cache_keys: Vec<String>,
    pub extensions: BTreeMap<String, Value>,
}
impl Derived {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_sentence_i_ds: required(&mut o, "sentenceIDs", strings)?,
            field_fact_i_ds: required(&mut o, "factIDs", strings)?,
            field_edge_i_ds: required(&mut o, "edgeIDs", strings)?,
            field_entity_i_ds: required(&mut o, "entityIDs", strings)?,
            field_chunk_i_ds: required(&mut o, "chunkIDs", strings)?,
            field_episode_link_count: required(&mut o, "episodeLinkCount", natural)?,
            field_embedding_cache_keys: required(&mut o, "embeddingCacheKeys", strings)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Coverage {
    pub field_from: String,
    pub field_to: String,
    pub extensions: BTreeMap<String, Value>,
}
impl Coverage {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_from: required(&mut o, "from", utc)?,
            field_to: required(&mut o, "to", utc)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub struct FileEntry {
    pub field_path: String,
    pub field_sha256: String,
    pub field_bytes: ExactNumber,
    pub extensions: BTreeMap<String, Value>,
}
impl FileEntry {
    pub(crate) fn decode(value: Value) -> ShapeResult<Self> {
        let mut o = object(value)?;
        Ok(Self {
            field_path: required(&mut o, "path", string)?,
            field_sha256: required(&mut o, "sha256", string)?,
            field_bytes: required(&mut o, "bytes", natural)?,
            extensions: o,
        })
    }
}
#[derive(Clone, Debug)]
pub enum Payload {
    Category(Category),
    Chunk(Chunk),
    Community(Community),
    Context(Context),
    Core(Core),
    Edge(Edge),
    Entity(Entity),
    Episode(Episode),
    EpisodeLink(EpisodeLink),
    Fact(Fact),
    FactLink(FactLink),
    Log(Log),
    Preference(Preference),
    Procedure(Procedure),
    Resource(Resource),
    SecretRef(SecretRef),
    Tombstone(Tombstone),
    Opaque(Value),
    Invalid,
}
impl Payload {
    pub(crate) fn decode(kind: &str, value: Value) -> ShapeResult<Self> {
        Ok(match kind {
            "category" => Self::Category(Category::decode(value)?),
            "chunk" => Self::Chunk(Chunk::decode(value)?),
            "community" => Self::Community(Community::decode(value)?),
            "context" => Self::Context(Context::decode(value)?),
            "core" => Self::Core(Core::decode(value)?),
            "edge" => Self::Edge(Edge::decode(value)?),
            "entity" => Self::Entity(Entity::decode(value)?),
            "episode" => Self::Episode(Episode::decode(value)?),
            "episodeLink" => Self::EpisodeLink(EpisodeLink::decode(value)?),
            "fact" => Self::Fact(Fact::decode(value)?),
            "factLink" => Self::FactLink(FactLink::decode(value)?),
            "log" => Self::Log(Log::decode(value)?),
            "preference" => Self::Preference(Preference::decode(value)?),
            "procedure" => Self::Procedure(Procedure::decode(value)?),
            "resource" => Self::Resource(Resource::decode(value)?),
            "secretRef" => Self::SecretRef(SecretRef::decode(value)?),
            "tombstone" => Self::Tombstone(Tombstone::decode(value)?),
            _ => Self::Opaque(value),
        })
    }
    pub fn extension_count(&self) -> usize {
        match self {
            Self::Category(x) => x.extensions.len(),
            Self::Chunk(x) => x.extensions.len(),
            Self::Community(x) => x.extensions.len(),
            Self::Context(x) => x.extensions.len(),
            Self::Core(x) => x.extensions.len(),
            Self::Edge(x) => x.extensions.len(),
            Self::Entity(x) => x.extensions.len(),
            Self::Episode(x) => x.extensions.len(),
            Self::EpisodeLink(x) => x.extensions.len(),
            Self::Fact(x) => x.extensions.len(),
            Self::FactLink(x) => x.extensions.len(),
            Self::Log(x) => x.extensions.len(),
            Self::Preference(x) => x.extensions.len(),
            Self::Procedure(x) => x.extensions.len(),
            Self::Resource(x) => x.extensions.len(),
            Self::SecretRef(x) => x.extensions.len(),
            Self::Tombstone(x) => x.extensions.len() + x.field_derived.extensions.len(),
            Self::Opaque(_) | Self::Invalid => 0,
        }
    }
}
