//! Passive typed source view. No native mapping, execution authority or lifecycle writes.
use crate::{Limits, Value, lexical, sha256};
use anyhow::{Context as _, Result, ensure};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    time::{Duration, Instant},
};
mod shapes;
pub use shapes::*;
pub const PIN: &str = "f341f0703d739edfdf94eba58e66a4cc7c925df7";
pub const KINDS: &[&str] = &[
    "category",
    "chunk",
    "community",
    "context",
    "core",
    "edge",
    "entity",
    "episode",
    "episodeLink",
    "fact",
    "factLink",
    "log",
    "preference",
    "procedure",
    "resource",
    "secretRef",
    "tombstone",
];
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Presence<T> {
    Absent,
    Null,
    Value(T),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactNumber(String);
impl ExactNumber {
    pub fn token(&self) -> &str {
        &self.0
    }
}
#[derive(Clone, Debug)]
pub struct ShapeError {
    pub field: String,
    pub code: &'static str,
}
type ShapeResult<T> = std::result::Result<T, ShapeError>;
fn error(code: &'static str) -> ShapeError {
    ShapeError {
        field: String::new(),
        code,
    }
}
fn object(v: Value) -> ShapeResult<BTreeMap<String, Value>> {
    if let Value::Object(o) = v {
        Ok(o)
    } else {
        Err(error("OBJECT_REQUIRED"))
    }
}
fn string(v: Value) -> ShapeResult<String> {
    if let Value::Text(s) = v {
        Ok(s)
    } else {
        Err(error("STRING_REQUIRED"))
    }
}
fn boolean(v: Value) -> ShapeResult<bool> {
    if let Value::Bool(b) = v {
        Ok(b)
    } else {
        Err(error("BOOLEAN_REQUIRED"))
    }
}
fn number(v: Value) -> ShapeResult<ExactNumber> {
    match v {
        Value::Integer(s) | Value::Decimal(s) => Ok(ExactNumber(s)),
        _ => Err(error("NUMBER_REQUIRED")),
    }
}
// Mathematical integer classification without conversion to an IEEE double or machine integer.
fn is_integer(s: &str) -> bool {
    let (mantissa, exponent) = s.split_once(['e', 'E']).unwrap_or((s, "0"));
    let digits: Vec<_> = mantissa.bytes().filter(u8::is_ascii_digit).collect();
    if digits.iter().all(|b| *b == b'0') {
        return true;
    }
    let exp = exponent
        .trim_start_matches(['+', '-'])
        .bytes()
        .fold(0i64, |n, b| {
            n.saturating_mul(10).saturating_add((b - b'0') as i64)
        });
    let exp = if exponent.starts_with('-') { -exp } else { exp };
    let fraction = mantissa.split_once('.').map_or(0, |(_, s)| s.len()) as i64;
    let required = fraction.saturating_sub(exp);
    required <= 0
        || (required as u64 <= digits.len() as u64
            && digits[digits.len() - required as usize..]
                .iter()
                .all(|b| *b == b'0'))
}
fn integer(v: Value) -> ShapeResult<ExactNumber> {
    let n = number(v)?;
    if is_integer(&n.0) {
        Ok(n)
    } else {
        Err(error("INTEGER_REQUIRED"))
    }
}
fn natural(v: Value) -> ShapeResult<ExactNumber> {
    let n = integer(v)?;
    if n.0.starts_with('-')
        && n.0
            .split(['e', 'E'])
            .next()
            .unwrap_or("")
            .bytes()
            .any(|b| b.is_ascii_digit() && b != b'0')
    {
        Err(error("NONNEGATIVE_REQUIRED"))
    } else {
        Ok(n)
    }
}
fn strings(v: Value) -> ShapeResult<Vec<String>> {
    if let Value::Array(a) = v {
        a.into_iter().map(string).collect()
    } else {
        Err(error("STRING_ARRAY_REQUIRED"))
    }
}
fn string_map(v: Value) -> ShapeResult<BTreeMap<String, String>> {
    object(v)?
        .into_iter()
        .map(|(k, v)| Ok((k, string(v)?)))
        .collect()
}
fn natural_map(v: Value) -> ShapeResult<BTreeMap<String, ExactNumber>> {
    object(v)?
        .into_iter()
        .map(|(k, v)| Ok((k, natural(v)?)))
        .collect()
}
fn file_entries(v: Value) -> ShapeResult<Vec<FileEntry>> {
    if let Value::Array(a) = v {
        a.into_iter().map(FileEntry::decode).collect()
    } else {
        Err(error("FILE_ARRAY_REQUIRED"))
    }
}
fn utc(v: Value) -> ShapeResult<String> {
    let s = string(v)?;
    let b = s.as_bytes();
    if b.len() != 20
        || [4, 7, 10, 13, 16, 19]
            .into_iter()
            .zip(b"--T::Z")
            .any(|(i, c)| b[i] != *c)
        || b.iter()
            .enumerate()
            .any(|(i, c)| ![4, 7, 10, 13, 16, 19].contains(&i) && !c.is_ascii_digit())
    {
        return Err(error("WHOLE_SECOND_UTC_REQUIRED"));
    }
    let n = |a: usize, z: usize| b[a..z].iter().fold(0u32, |n, b| n * 10 + (b - b'0') as u32);
    let y = n(0, 4);
    let m = n(5, 7);
    let d = n(8, 10);
    let leap = y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        _ => 0,
    };
    if y == 0 || d == 0 || d > days || n(11, 13) > 23 || n(14, 16) > 59 || n(17, 19) > 59 {
        return Err(error("UTC_CALENDAR_RANGE"));
    }
    Ok(s)
}
fn at(mut e: ShapeError, key: &str) -> ShapeError {
    e.field = if e.field.is_empty() {
        key.into()
    } else {
        format!("{key}.{}", e.field)
    };
    e
}
fn required<T>(
    o: &mut BTreeMap<String, Value>,
    key: &str,
    f: impl FnOnce(Value) -> ShapeResult<T>,
) -> ShapeResult<T> {
    f(o.remove(key)
        .ok_or_else(|| at(error("REQUIRED_FIELD"), key))?)
    .map_err(|e| at(e, key))
}
fn optional<T>(
    o: &mut BTreeMap<String, Value>,
    key: &str,
    nullable: bool,
    f: impl FnOnce(Value) -> ShapeResult<T>,
) -> ShapeResult<Presence<T>> {
    match o.remove(key) {
        None => Ok(Presence::Absent),
        Some(Value::Null) if nullable => Ok(Presence::Null),
        Some(v) => f(v).map(Presence::Value).map_err(|e| at(e, key)),
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Locator {
    pub path: String,
    pub line: usize,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LocalKey {
    pub domain: String,
    pub parts: Vec<String>,
}
#[derive(Clone, Debug)]
pub struct Record {
    pub locator: Locator,
    pub kind: String,
    pub byte_offset: usize,
    pub byte_len: usize,
    pub original_sha256: String,
    pub key: Option<LocalKey>,
    pub payload: Payload,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceState {
    Resolved,
    Missing,
    Ambiguous,
    External,
}
#[derive(Clone, Debug)]
pub struct Reference {
    pub owner: usize,
    pub field: String,
    pub target_kind: String,
    pub target_key: String,
    pub state: ReferenceState,
    pub target_record: Option<usize>,
}
#[derive(Clone, Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Diagnostic {
    pub code: String,
    pub field: String,
    pub locator: Option<Locator>,
}
#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MappingLimit {
    pub source_kind: String,
    pub records: usize,
    pub prospective_target: String,
    pub original_bytes_retained: bool,
    pub semantic_mapping_performed: bool,
    pub blockers: Vec<String>,
}
#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnalysisReport {
    pub format: String,
    pub status: String,
    pub profile_commit: String,
    pub inventory_sha256: String,
    pub typed_records: usize,
    pub invalid_records: usize,
    pub opaque_records: usize,
    pub unknown_fields_retained: usize,
    pub manifest_shape_valid: bool,
    pub manifest_coverage_checked: bool,
    pub manifest_scopes_checked: bool,
    pub identity_conflicts: usize,
    pub references: usize,
    pub references_resolved: usize,
    pub references_missing: usize,
    pub references_ambiguous: usize,
    pub references_external: usize,
    pub diagnostics: Vec<Diagnostic>,
    pub diagnostics_omitted: usize,
    pub mapping_limits: Vec<MappingLimit>,
    pub integrity_validation_performed: bool,
    pub pinned_field_shape_validation_performed: bool,
    pub full_schema_validation_performed: bool,
    pub full_semantic_validation_performed: bool,
    pub canonical_validation_performed: bool,
    pub authentication_performed: bool,
    pub source_authority_confirmed: bool,
    pub original_bytes_retained: bool,
    pub native_import_allowed: bool,
    pub native_mapping_performed: bool,
    pub lifecycle_applied: bool,
    pub source_writes_performed: bool,
    pub acknowledgement_can_override: bool,
    pub conformance_awarded: Option<String>,
    pub gates: Vec<String>,
}
pub struct Archive {
    pub manifest: Option<Manifest>,
    pub records: Vec<Record>,
    pub references: Vec<Reference>,
    pub report: AnalysisReport,
    files: BTreeMap<String, Vec<u8>>,
}
impl Archive {
    pub fn files(&self) -> &BTreeMap<String, Vec<u8>> {
        &self.files
    }
    pub fn original_record(&self, record: &Record) -> Option<&[u8]> {
        self.files
            .get(&record.locator.path)?
            .get(record.byte_offset..record.byte_offset.checked_add(record.byte_len)?)
    }
}
fn kind(p: &str) -> Option<&str> {
    match p {
        "audit/tombstones.jsonl" => Some("tombstone"),
        "audit/log.jsonl" => Some("log"),
        _ => p
            .strip_prefix("items/")?
            .strip_suffix(".jsonl")
            .filter(|s| !s.is_empty() && !s.contains('/')),
    }
}
fn value_text<'a>(o: &'a BTreeMap<String, Value>, k: &str) -> Option<&'a str> {
    if let Some(Value::Text(s)) = o.get(k) {
        Some(s)
    } else {
        None
    }
}
fn key(k: &str, o: &BTreeMap<String, Value>, line: usize) -> Option<LocalKey> {
    let fields: &[&str] = match k {
        "factLink" => &["srcFactID", "dstFactID", "linkType"],
        "episodeLink" => &["srcEpisodeID", "dstEpisodeID", "linkType"],
        "category" => &["name"],
        "preference" => &["key"],
        "log" => {
            return Some(LocalKey {
                domain: "ordered_log_not_external_id".into(),
                parts: vec![line.to_string()],
            });
        }
        _ if KINDS.contains(&k) => &["id"],
        _ => return None,
    };
    let parts = fields
        .iter()
        .map(|f| value_text(o, f).map(str::to_owned))
        .collect::<Option<Vec<_>>>()?;
    Some(LocalKey {
        domain: if fields == ["id"] {
            "global_id".into()
        } else {
            k.into()
        },
        parts,
    })
}
fn refs(k: &str, o: &BTreeMap<String, Value>, owner: usize) -> Vec<Reference> {
    let rules: &[(&str, &str)] = match k {
        "episode" => &[
            ("contextID", "context"),
            ("vaultRefs", "secretRef"),
            ("categories", "category"),
        ],
        "edge" => &[
            ("srcEntityID", "entity"),
            ("dstEntityID", "entity"),
            ("evidenceEpisodeIDs", "episode"),
            ("supersededBy", "edge"),
        ],
        "fact" => &[("episodeID", "episode"), ("supersededBy", "fact")],
        "factLink" => &[("srcFactID", "fact"), ("dstFactID", "fact")],
        "episodeLink" => &[("srcEpisodeID", "episode"), ("dstEpisodeID", "episode")],
        "chunk" => &[("resourceID", "resource")],
        "community" => &[("memberEntityIDs", "entity")],
        "context" => &[("parentID", "context")],
        "log" => &[("targetID", "*")],
        _ => &[],
    };
    let mut out = Vec::new();
    let mut add = |field: &str, target: &str, value: &Value| {
        let vs = if let Value::Array(a) = value {
            a.iter().collect()
        } else {
            vec![value]
        };
        for v in vs {
            if let Value::Text(s) = v {
                out.push(Reference {
                    owner,
                    field: field.into(),
                    target_kind: target.into(),
                    target_key: s.clone(),
                    state: ReferenceState::Missing,
                    target_record: None,
                });
            }
        }
    };
    for (f, t) in rules {
        if let Some(v) = o.get(*f) {
            add(f, t, v);
        }
    }
    if k == "tombstone" {
        if let (Some(t), Some(v)) = (value_text(o, "targetKind"), o.get("targetID")) {
            add("targetID", t, v);
        }
        if let Some(Value::Object(d)) = o.get("derived") {
            for (f, t) in [
                ("sentenceIDs", "sentence"),
                ("factIDs", "fact"),
                ("edgeIDs", "edge"),
                ("entityIDs", "entity"),
                ("chunkIDs", "chunk"),
            ] {
                if let Some(v) = d.get(f) {
                    add(&format!("derived.{f}"), t, v);
                }
            }
        }
    }
    out
}
fn diagnostic(report: &mut AnalysisReport, code: &str, field: &str, locator: Option<&Locator>) {
    if report.diagnostics.len() < 4096 {
        report.diagnostics.push(Diagnostic {
            code: code.into(),
            field: field.into(),
            locator: locator.cloned(),
        });
    } else {
        report.diagnostics_omitted += 1;
    }
}
fn target(k: &str) -> &'static str {
    match k {
        "episode" | "fact" => "memory_assertion_candidate_only",
        "entity" | "category" | "community" | "context" => "entity_metadata_candidate_only",
        "edge" | "episodeLink" | "factLink" => "relation_candidate_only",
        "resource" | "chunk" | "core" | "procedure" | "preference" => {
            "document_data_candidate_only"
        }
        "secretRef" => "quarantined_reference_metadata_only",
        "tombstone" | "log" => "inert_audit_only",
        _ => "opaque_source_only",
    }
}
fn limits_for(k: &str) -> Vec<String> {
    let mut b = vec![
        "NO_NATIVE_MAPPING_IMPLEMENTED",
        "SOURCE_AUTHORITY_UNCONFIRMED",
        "TRUST_UNVERIFIED",
        "SOURCE_BYTES_ONLY_ROUNDTRIP",
    ];
    match k {
        "tombstone" | "log" => b.push("LIFECYCLE_DELETE_REDACT_NO_RESURRECTION_UNIMPLEMENTED"),
        "edge" | "fact" => b.push("BITEMPORAL_SUPERSESSION_UNIMPLEMENTED"),
        "core" | "procedure" | "preference" => b.push("INSTRUCTIONS_SETTINGS_JOBS_INERT"),
        "context" | "community" => b.push("SOURCE_SCOPE_IS_NOT_HOST_AUTHORITY"),
        "secretRef" => b.push("NO_SECRET_ACCESS_OR_SECRET_SAFETY_ATTESTATION"),
        "resource" => b.push("URI_AND_CONTENT_HASH_UNRESOLVED_NO_FETCH"),
        "embeddings" => b.push("VECTOR_MODEL_DIMENSION_AND_BINDINGS_UNVERIFIED"),
        _ if !KINDS.contains(&k) => b.push("UNKNOWN_KIND_NO_SEMANTIC_MAPPING"),
        _ => {}
    }
    b.into_iter().map(str::to_owned).collect()
}
fn cycles(
    records: &[Record],
    references: &[Reference],
    report: &mut AnalysisReport,
    l: &Limits,
    start: Instant,
) -> Result<()> {
    let edges: BTreeMap<usize, usize> = references
        .iter()
        .filter(|r| {
            r.state == ReferenceState::Resolved
                && (r.field == "parentID" || r.field == "supersededBy")
        })
        .map(|r| (r.owner, r.target_record.unwrap()))
        .collect();
    let mut done = BTreeSet::new();
    for first in edges.keys() {
        let mut path = BTreeSet::new();
        let mut current = *first;
        while !done.contains(&current) {
            l.check(start)?;
            if !path.insert(current) {
                diagnostic(
                    report,
                    "REFERENCE_CYCLE",
                    "parentID_or_supersededBy",
                    Some(&records[current].locator),
                );
                report.status = "blocked".into();
                break;
            }
            if let Some(n) = edges.get(&current) {
                current = *n;
            } else {
                break;
            }
        }
        done.extend(path);
    }
    Ok(())
}
// Bound retained JSON complexity across the entire view, including opaque kinds.
fn account(value: &Value, nodes: &mut usize, l: &Limits, start: Instant) -> Result<()> {
    l.check(start)?;
    *nodes += 1;
    ensure!(*nodes <= l.nodes, "PM_VIEW_TOTAL_NODES");
    match value {
        Value::Object(o) => {
            for v in o.values() {
                account(v, nodes, l, start)?;
            }
        }
        Value::Array(a) => {
            for v in a {
                account(v, nodes, l, start)?;
            }
        }
        _ => {}
    }
    Ok(())
}
/// Analyze supplied immutable bytes only. Integrity is a separate capability: use
/// the converter's read wrapper to bind this view to the hardened directory reader.
pub fn analyze(files: BTreeMap<String, Vec<u8>>, limits: &Limits) -> Result<Archive> {
    let mut l = limits.clone();
    l.input_bytes = l.input_bytes.min(64 * 1024 * 1024);
    l.depth = l.depth.min(32);
    l.duration = l.duration.min(Duration::from_secs(30));
    l.nodes = l.nodes.min(1_000_000);
    let start = Instant::now();
    l.check(start)?;
    ensure!(
        files.len() <= 4096
            && files
                .values()
                .try_fold(0usize, |n, b| n.checked_add(b.len()))
                .is_some_and(|n| n <= l.input_bytes)
            && files.values().all(|b| b.len() <= 16 * 1024 * 1024),
        "PM_VIEW_LIMIT"
    );
    let mut folded = BTreeSet::new();
    for p in files.keys() {
        ensure!(
            !p.is_empty()
                && p.len() <= 1024
                && p.split('/').count() <= 16
                && p.split('/').all(|c| !c.is_empty()
                    && c != "."
                    && c != ".."
                    && c.len() <= 255
                    && !c.ends_with('.')
                    && c.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))),
            "PM_VIEW_PATH"
        );
        ensure!(folded.insert(p.to_ascii_lowercase()), "PM_VIEW_PATH_ALIAS");
        ensure!(
            kind(p).is_some()
                || p.starts_with("embeddings/")
                || ["manifest.json", "CHECKSUMS", "manifest.sig"].contains(&p.as_str()),
            "PM_VIEW_DATA_PATH"
        );
    }
    let hashes: BTreeMap<_, _> = files.iter().map(|(p, b)| (p, sha256(b))).collect();
    let mut report = AnalysisReport {
        format: "smem.portable-memory-analysis/1".into(),
        status: "review_required".into(),
        profile_commit: PIN.into(),
        inventory_sha256: sha256(&serde_json::to_vec(&hashes)?),
        typed_records: 0,
        invalid_records: 0,
        opaque_records: 0,
        unknown_fields_retained: 0,
        manifest_shape_valid: false,
        manifest_coverage_checked: false,
        manifest_scopes_checked: false,
        identity_conflicts: 0,
        references: 0,
        references_resolved: 0,
        references_missing: 0,
        references_ambiguous: 0,
        references_external: 0,
        diagnostics: vec![],
        diagnostics_omitted: 0,
        mapping_limits: vec![],
        integrity_validation_performed: false,
        pinned_field_shape_validation_performed: true,
        full_schema_validation_performed: false,
        full_semantic_validation_performed: false,
        canonical_validation_performed: false,
        authentication_performed: false,
        source_authority_confirmed: false,
        original_bytes_retained: true,
        native_import_allowed: false,
        native_mapping_performed: false,
        lifecycle_applied: false,
        source_writes_performed: false,
        acknowledgement_can_override: false,
        conformance_awarded: None,
        gates: vec![
            "NO_NATIVE_IMPORT",
            "LIFECYCLE_LEDGER_UNIMPLEMENTED",
            "BITEMPORAL_HISTORY_UNIMPLEMENTED",
            "TRUST_UNVERIFIED",
            "SOURCE_AUTHORITY_UNCONFIRMED",
            "CANONICAL_WRITER_UNIMPLEMENTED",
            "UNKNOWN_FIELDS_RETAINED_NOT_EXECUTED",
            "RFC_1_2_FEATURES_NOT_ADOPTED",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    };
    let raw = files.get("manifest.json").context("PM_VIEW_MANIFEST")?;
    ensure!(raw.len() <= 1024 * 1024, "PM_VIEW_MANIFEST_LIMIT");
    let parsed_manifest = lexical::parse(raw, &l)?;
    let mut total_nodes = 0;
    account(&parsed_manifest, &mut total_nodes, &l, start)?;
    let mut manifest = match Manifest::decode(parsed_manifest) {
        Ok(m) => Some(m),
        Err(e) => {
            diagnostic(&mut report, e.code, &e.field, None);
            report.status = "blocked".into();
            None
        }
    };
    if let Some(m) = &manifest {
        ensure!(
            ["1.0.0", "1.1.0"].contains(&m.field_format.as_str()),
            "PM_VIEW_VERSION"
        );
        if !["L0", "L1", "L2", "L3"].contains(&m.field_conformance_level.as_str())
            || !["full", "incremental"].contains(&m.field_export_mode.as_str())
        {
            diagnostic(
                &mut report,
                "MANIFEST_ENUM",
                "conformanceLevel_or_exportMode",
                None,
            );
            report.status = "blocked".into();
            manifest = None;
        }
    }
    report.manifest_shape_valid = manifest.is_some();
    if let Some(m) = &manifest {
        report.unknown_fields_retained += m.extensions.len()
            + m.field_files
                .iter()
                .map(|f| f.extensions.len())
                .sum::<usize>();
        if matches!(&m.field_coverage, Presence::Value(c) if !c.extensions.is_empty()) {
            diagnostic(&mut report, "COVERAGE_UNKNOWN_FIELD", "coverage", None);
            report.status = "blocked".into();
            report.manifest_shape_valid = false;
        }
    }
    let mut records = Vec::new();
    let mut references = Vec::new();
    let mut indices = BTreeMap::<LocalKey, Vec<usize>>::new();
    let mut counts = BTreeMap::<String, usize>::new();
    let mut times = Vec::new();
    let mut scopes = BTreeSet::new();
    for (path, raw) in &files {
        l.check(start)?;
        let Some(k) = kind(path) else { continue };
        ensure!(
            !raw.is_empty() && raw.ends_with(b"\n") && !raw.contains(&b'\r'),
            "PM_VIEW_JSONL"
        );
        let mut offset = 0;
        for (line, bytes) in raw[..raw.len() - 1].split(|b| *b == b'\n').enumerate() {
            l.check(start)?;
            ensure!(
                records.len() < 100_000.min(l.objects) && bytes.len() <= 1024 * 1024,
                "PM_VIEW_RECORD_LIMIT"
            );
            let loc = Locator {
                path: path.clone(),
                line: line + 1,
            };
            let value = lexical::parse(bytes, &l)?;
            account(&value, &mut total_nodes, &l, start)?;
            let Value::Object(o) = &value else {
                anyhow::bail!("PM_VIEW_OBJECT")
            };
            let local_key = key(k, o, line + 1);
            let rs = refs(k, o, records.len());
            let interval_bad = matches!((value_text(o,"tValidFrom"),value_text(o,"tValidTo")),(Some(a),Some(b)) if a>b);
            let episode_time = if k == "episode" {
                value_text(o, "eventTime").map(str::to_owned)
            } else {
                None
            };
            let scope = if k == "episode" {
                value_text(o, "contextID")
            } else if k == "context" {
                value_text(o, "id")
            } else {
                None
            }
            .map(str::to_owned);
            let mut payload = match Payload::decode(k, value) {
                Ok(v) => v,
                Err(e) => {
                    diagnostic(&mut report, e.code, &e.field, Some(&loc));
                    report.status = "blocked".into();
                    Payload::Invalid
                }
            };
            if let Payload::Tombstone(t) = &payload
                && !["delete", "redact"].contains(&t.field_op.as_str())
            {
                diagnostic(&mut report, "TOMBSTONE_OP_ENUM", "op", Some(&loc));
                report.status = "blocked".into();
                payload = Payload::Invalid;
            }
            let valid = !matches!(payload, Payload::Invalid);
            if valid {
                if KINDS.contains(&k) {
                    report.typed_records += 1;
                    report.unknown_fields_retained += payload.extension_count();
                } else {
                    report.opaque_records += 1;
                }
                if let Some(key) = &local_key {
                    if key.parts.iter().any(String::is_empty) {
                        diagnostic(&mut report, "EMPTY_IDENTITY", "identity", Some(&loc));
                        report.status = "blocked".into();
                    }
                    let group = indices.entry(key.clone()).or_default();
                    if !group.is_empty() {
                        report.identity_conflicts += 1;
                        diagnostic(&mut report, "IDENTITY_CONFLICT", "identity", Some(&loc));
                        report.status = "blocked".into();
                    }
                    group.push(records.len());
                }
                ensure!(
                    references.len().saturating_add(rs.len()) <= 200_000.min(l.relations),
                    "PM_VIEW_REFERENCE_LIMIT"
                );
                references.extend(rs);
                if let Some(t) = episode_time {
                    times.push(t);
                }
                if let Some(s) = scope {
                    scopes.insert(s);
                }
                if interval_bad {
                    diagnostic(
                        &mut report,
                        "REVERSED_VALID_INTERVAL",
                        "tValidTo",
                        Some(&loc),
                    );
                    report.status = "blocked".into();
                }
                if KINDS.contains(&k) {
                    let expected = if k == "tombstone" {
                        "audit/tombstones.jsonl".into()
                    } else if k == "log" {
                        "audit/log.jsonl".into()
                    } else {
                        format!("items/{k}.jsonl")
                    };
                    if *path != expected {
                        diagnostic(&mut report, "NONCANONICAL_KIND_PATH", "path", Some(&loc));
                        report.status = "blocked".into();
                    }
                }
            } else {
                report.invalid_records += 1;
            }
            *counts.entry(k.into()).or_default() += 1;
            records.push(Record {
                locator: loc,
                kind: k.into(),
                byte_offset: offset,
                byte_len: bytes.len() + 1,
                original_sha256: sha256(&raw[offset..offset + bytes.len() + 1]),
                key: if valid { local_key } else { None },
                payload,
            });
            offset += bytes.len() + 1;
        }
    }
    for r in &mut references {
        l.check(start)?;
        if r.target_kind != "*" && !KINDS.contains(&r.target_kind.as_str()) {
            r.state = ReferenceState::External;
            report.references_external += 1;
            continue;
        }
        let domain = if ["category", "preference"].contains(&r.target_kind.as_str()) {
            r.target_kind.clone()
        } else {
            "global_id".into()
        };
        if let Some(group) = indices.get(&LocalKey {
            domain,
            parts: vec![r.target_key.clone()],
        }) {
            if group.len() > 1 {
                r.state = ReferenceState::Ambiguous;
                report.references_ambiguous += 1;
            } else if r.target_kind == "*" || records[group[0]].kind == r.target_kind {
                r.state = ReferenceState::Resolved;
                r.target_record = Some(group[0]);
                report.references_resolved += 1;
            } else {
                report.references_missing += 1;
                diagnostic(
                    &mut report,
                    "REFERENCE_KIND_MISMATCH",
                    &r.field,
                    Some(&records[r.owner].locator),
                );
                report.status = "blocked".into();
            }
        } else {
            report.references_missing += 1;
        }
    }
    report.references = references.len();
    cycles(&records, &references, &mut report, &l, start)?;
    if let Some(m) = &manifest {
        if m.field_export_mode == "incremental" && !matches!(m.field_since, Presence::Value(_)) {
            diagnostic(&mut report, "INCREMENTAL_SINCE_REQUIRED", "since", None);
            report.status = "blocked".into();
        }
        if let Presence::Value(c) = &m.field_coverage {
            report.manifest_coverage_checked = true;
            times.sort();
            if times.first() != Some(&c.field_from) || times.last() != Some(&c.field_to) {
                diagnostic(&mut report, "COVERAGE_MISMATCH", "coverage", None);
                report.status = "blocked".into();
            }
        }
        if let Presence::Value(s) = &m.field_scopes {
            report.manifest_scopes_checked = true;
            if *s != scopes.into_iter().collect::<Vec<_>>() {
                diagnostic(&mut report, "SCOPES_MISMATCH", "scopes", None);
                report.status = "blocked".into();
            }
        }
    }
    if files.keys().any(|p| p.starts_with("embeddings/")) {
        counts.insert(
            "embeddings".into(),
            files
                .keys()
                .filter(|p| p.starts_with("embeddings/"))
                .count(),
        );
    }
    report.mapping_limits = counts
        .into_iter()
        .map(|(k, n)| MappingLimit {
            prospective_target: target(&k).into(),
            blockers: limits_for(&k),
            source_kind: k,
            records: n,
            original_bytes_retained: true,
            semantic_mapping_performed: false,
        })
        .collect();
    l.check(start)?;
    Ok(Archive {
        manifest,
        records,
        references,
        report,
        files,
    })
}
