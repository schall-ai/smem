//! U01: inert Platform Memory model and source-bound projection plans.
//! No native writes, platform execution, model calls, grants or lifecycle application.
use crate::{Bundle, Identity, Kind, Limits, Raw, codecs, lexical, sha256, validate};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    time::Instant,
};
mod plan;
pub use plan::*;
pub const SOURCE_FORMAT: &str = "smem.platform-source/0";
pub const PROFILE_FORMAT: &str = "smem.platform-memory/0";
pub const NAMESPACE: &str = "schall.platform-memory/0";
pub const MAPPING_VERSION: &str = "platform-projection/0.1";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlatformKind {
    SystemObject,
    DataStructure,
    Layout,
    LayoutObject,
    FunctionContainer,
    Dependency,
    Requirement,
    Decision,
    Issue,
    Experiment,
    TestResult,
    HistoricalContext,
}
impl PlatformKind {
    pub fn core_kind(&self) -> Kind {
        match self {
            Self::SystemObject | Self::LayoutObject => Kind::Entity,
            Self::Issue | Self::TestResult => Kind::Event,
            _ => Kind::Document,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevisionRef {
    pub object: Identity,
    pub revision: String,
    pub external: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parents {
    pub revision: String,
    pub parents: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TestStatus {
    NotRun,
    Passed,
    Failed,
    Error,
    Unsupported,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TestMethod {
    Static,
    Simulated,
    Executed,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestClaim {
    pub revision: String,
    pub status: TestStatus,
    pub method: TestMethod,
    pub suite_sha256: Option<String>,
    pub code_sha256: Option<String>,
    pub input_sha256: Option<String>,
    pub evidence_sha256: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub object: Identity,
    pub kind: PlatformKind,
    pub ancestry: Vec<Parents>,
    pub test_claims: Vec<TestClaim>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DependencyKind {
    UsesDefinition,
    UsesSchema,
    ImplementsRequirement,
    ChecksExperiment,
    RecordsDecision,
    ObservesIssue,
    DerivesFrom,
    ContextMember,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dependency {
    pub id: String,
    pub from: RevisionRef,
    pub to: RevisionRef,
    pub kind: DependencyKind,
    pub required: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepresentationKind {
    Original,
    Relational,
    Graph,
    Vector,
    TrainingDataset,
    History,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transformation {
    pub id: String,
    pub version: String,
    pub parameters_sha256: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VectorKey {
    pub subject: Identity,
    pub revision: String,
    pub segment: String,
    pub model: String,
    pub model_digest: String,
    pub preprocessing: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Output {
    Original { source: RevisionRef },
    Record { source: RevisionRef },
    Graph { relations: Vec<Identity> },
    Vector { key: VectorKey },
    TrainingDataset { sha256: String },
    History { revisions: Vec<RevisionRef> },
    Unavailable { reason: Unavailable },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unavailable {
    NotMaterialized,
    Unsupported,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Representation {
    pub id: String,
    pub owner: RevisionRef,
    pub kind: RepresentationKind,
    pub sources: Vec<RevisionRef>,
    pub depends_on: Vec<String>,
    pub transformation: Option<Transformation>,
    pub output: Output,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub format: String,
    pub version: u32,
    pub platform_id: String,
    pub adapter_id: String,
    pub adapter_version: String,
    pub records: Vec<Record>,
    pub dependencies: Vec<Dependency>,
    pub representations: Vec<Representation>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub format: String,
    pub version: u32,
    pub bundle: Bundle,
    pub profile: Profile,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum InputFormat {
    SourceJson,
    ExchangeJson,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Origin {
    File {
        format: InputFormat,
        sha256: String,
    },
    PortableMemorySnapshot {
        inventory_sha256: String,
        mapping_sha256: String,
        source_records: usize,
        mapped_records: usize,
        source_files: usize,
    },
}
pub struct Snapshot {
    model: Source,
    origin: Origin,
    model_sha256: String,
    original_input: Option<Vec<u8>>,
    carrier_raw: Option<(usize, Raw)>,
}
impl Snapshot {
    pub fn source(&self) -> &Source {
        &self.model
    }
    pub fn origin(&self) -> &Origin {
        &self.origin
    }
    pub fn original_input(&self) -> Option<&[u8]> {
        self.original_input.as_deref()
    }
    /// A generic inert carrier, not a native candidate or an executed projection.
    pub fn carrier(&self, l: &Limits) -> Result<Bundle> {
        let bounded = budget(l);
        let l = &bounded;
        let start = Instant::now();
        l.check(start)?;
        validate_source(&self.model, &remaining(l, start)?)?;
        let mut b = self.model.bundle.clone();
        let (position, raw) = if let Some((n, r)) = &self.carrier_raw {
            (*n, r.clone())
        } else {
            (
                b.extensions.len(),
                Raw::new(
                    "application/json",
                    &serde_json::to_vec(&self.model.profile)?,
                ),
            )
        };
        b.extensions.insert(
            position,
            crate::Extension {
                namespace: NAMESPACE.into(),
                required: false,
                raw,
            },
        );
        validate(&b, &remaining(l, start)?)?;
        codecs::write_json(&b, &remaining(l, start)?)?;
        l.check(start)?;
        Ok(b)
    }
}
fn id(s: &str) -> Result<()> {
    ensure!(
        !s.is_empty() && s.len() <= 1024 && !s.chars().any(char::is_control),
        "PLATFORM_ID"
    );
    Ok(())
}
fn identity(i: &Identity) -> Result<()> {
    id(&i.namespace)?;
    id(&i.scope)?;
    id(&i.id)
}
fn digest(s: &str) -> Result<()> {
    ensure!(crate::validate::digest(s), "PLATFORM_DIGEST");
    Ok(())
}
fn parse<T: serde::de::DeserializeOwned>(raw: &[u8], l: &Limits) -> Result<T> {
    let mut wire = l.clone();
    wire.depth = l.depth.saturating_mul(3).saturating_add(16).min(96);
    lexical::parse(raw, &wire)?;
    serde_json::from_slice(raw).map_err(|_| anyhow::anyhow!("PLATFORM_JSON_SHAPE"))
}
struct Index<'a> {
    objects: BTreeMap<&'a Identity, &'a crate::Object>,
    records: BTreeMap<&'a Identity, &'a Record>,
    revisions: BTreeMap<(&'a Identity, &'a str), &'a crate::Revision>,
}
impl<'a> Index<'a> {
    fn new(s: &'a Source) -> Self {
        Self {
            objects: s.bundle.objects.iter().map(|o| (&o.id, o)).collect(),
            records: s.profile.records.iter().map(|r| (&r.object, r)).collect(),
            revisions: s
                .bundle
                .objects
                .iter()
                .flat_map(|o| o.revisions.iter().map(move |r| ((&o.id, r.id.as_str()), r)))
                .collect(),
        }
    }
    fn reference(&self, r: &RevisionRef, allow_external: bool) -> Result<()> {
        identity(&r.object)?;
        id(&r.revision)?;
        ensure!(
            (allow_external && r.external)
                || (!r.external
                    && self
                        .revisions
                        .contains_key(&(&r.object, r.revision.as_str()))),
            "PLATFORM_REFERENCE"
        );
        Ok(())
    }
}
fn topological(
    n: usize,
    edges: impl Iterator<Item = (usize, usize)>,
    l: &Limits,
    start: Instant,
) -> Result<Vec<usize>> {
    let mut incoming = vec![0usize; n];
    let mut children = vec![Vec::new(); n];
    let mut count = 0;
    for (from, to) in edges {
        l.check(start)?;
        count += 1;
        ensure!(
            count <= l.nodes && from < n && to < n,
            "PLATFORM_EDGE_LIMIT"
        );
        incoming[to] += 1;
        children[from].push(to);
    }
    let mut ready: VecDeque<_> = incoming
        .iter()
        .enumerate()
        .filter(|(_, n)| **n == 0)
        .map(|(i, _)| i)
        .collect();
    let mut order = Vec::new();
    while let Some(i) = ready.pop_front() {
        l.check(start)?;
        order.push(i);
        for child in &children[i] {
            incoming[*child] -= 1;
            if incoming[*child] == 0 {
                ready.push_back(*child);
            }
        }
    }
    ensure!(order.len() == n, "PLATFORM_CYCLE");
    Ok(order)
}
fn validate_source(s: &Source, l: &Limits) -> Result<()> {
    let bounded = budget(l);
    let l = &bounded;
    let start = Instant::now();
    l.check(start)?;
    ensure!(
        s.format == SOURCE_FORMAT
            && s.version == 0
            && s.profile.format == PROFILE_FORMAT
            && s.profile.version == 0,
        "PLATFORM_VERSION"
    );
    validate(&s.bundle, l)?;
    ensure!(
        !s.bundle
            .required
            .iter()
            .any(|c| c == crate::NATIVE_ROUNDTRIP_CAPABILITY)
            && !s.bundle.extensions.iter().any(|e| e.namespace == NAMESPACE),
        "PLATFORM_RESERVED_PROFILE"
    );
    for x in [
        &s.profile.platform_id,
        &s.profile.adapter_id,
        &s.profile.adapter_version,
    ] {
        id(x)?;
    }
    ensure!(
        !s.profile.records.is_empty()
            && s.profile.records.len() == s.bundle.objects.len()
            && s.profile.records.len() <= l.objects
            && s.profile.dependencies.len() <= l.relations
            && s.profile.representations.len() <= l.objects,
        "PLATFORM_RECORD_LIMIT"
    );
    let index = Index::new(s);
    ensure!(
        index.records.len() == s.profile.records.len(),
        "PLATFORM_DUPLICATE_RECORD"
    );
    let mut parent_count = 0;
    let mut claims = 0;
    for r in &s.profile.records {
        l.check(start)?;
        let o = index.objects.get(&r.object).context("PLATFORM_OBJECT")?;
        ensure!(o.kind == r.kind.core_kind(), "PLATFORM_CORE_KIND");
        let ancestors: BTreeMap<_, _> = r
            .ancestry
            .iter()
            .enumerate()
            .map(|(i, p)| (p.revision.as_str(), i))
            .collect();
        ensure!(
            ancestors.len() == r.ancestry.len()
                && ancestors.len() == o.revisions.len()
                && o.revisions
                    .iter()
                    .all(|v| ancestors.contains_key(v.id.as_str())),
            "PLATFORM_ANCESTRY"
        );
        let mut edges = Vec::new();
        for (i, p) in r.ancestry.iter().enumerate() {
            let mut seen = BTreeSet::new();
            for parent in &p.parents {
                parent_count += 1;
                ensure!(
                    parent_count <= l.nodes && seen.insert(parent),
                    "PLATFORM_PARENT_LIMIT"
                );
                edges.push((
                    *ancestors.get(parent.as_str()).context("PLATFORM_PARENT")?,
                    i,
                ));
            }
        }
        topological(r.ancestry.len(), edges.into_iter(), l, start)?;
        let mut tests = BTreeSet::new();
        for t in &r.test_claims {
            claims += 1;
            ensure!(
                claims <= l.nodes
                    && r.kind == PlatformKind::TestResult
                    && ancestors.contains_key(t.revision.as_str())
                    && tests.insert(&t.revision),
                "PLATFORM_TEST_CLAIM"
            );
            for h in [
                &t.suite_sha256,
                &t.code_sha256,
                &t.input_sha256,
                &t.evidence_sha256,
            ]
            .into_iter()
            .flatten()
            {
                digest(h)?;
            }
            if t.status != TestStatus::NotRun {
                ensure!(
                    [
                        &t.suite_sha256,
                        &t.code_sha256,
                        &t.input_sha256,
                        &t.evidence_sha256
                    ]
                    .iter()
                    .all(|x| x.is_some()),
                    "PLATFORM_TEST_BINDING"
                );
            }
        }
        ensure!(
            (r.kind == PlatformKind::TestResult && tests.len() == o.revisions.len())
                || (r.kind != PlatformKind::TestResult && tests.is_empty()),
            "PLATFORM_TEST_CLAIM"
        );
    }
    let mut dependencies = BTreeSet::new();
    for d in &s.profile.dependencies {
        l.check(start)?;
        id(&d.id)?;
        ensure!(dependencies.insert(&d.id), "PLATFORM_DUPLICATE_DEPENDENCY");
        index.reference(&d.from, false)?;
        index.reference(&d.to, true)?;
        if !d.to.external {
            let from = &index.records[&d.from.object].kind;
            let to = &index.records[&d.to.object].kind;
            let good = match d.kind {
                DependencyKind::UsesDefinition => {
                    matches!(from, PlatformKind::Layout | PlatformKind::LayoutObject)
                        && *to == PlatformKind::FunctionContainer
                }
                DependencyKind::UsesSchema => *to == PlatformKind::DataStructure,
                DependencyKind::ImplementsRequirement => *to == PlatformKind::Requirement,
                DependencyKind::ChecksExperiment => {
                    *from == PlatformKind::TestResult && *to == PlatformKind::Experiment
                }
                DependencyKind::RecordsDecision => *to == PlatformKind::Decision,
                DependencyKind::ObservesIssue => *to == PlatformKind::Issue,
                _ => true,
            };
            ensure!(good, "PLATFORM_DEPENDENCY_KIND");
        }
    }
    let relation_index: BTreeMap<_, _> = s.bundle.relations.iter().map(|r| (&r.id, r)).collect();
    let assets: BTreeSet<_> = s.bundle.attachments.iter().map(|a| &a.sha256).collect();
    let vectors: BTreeSet<_> = s
        .bundle
        .embeddings
        .iter()
        .map(|e| {
            (
                &e.subject,
                e.revision.as_str(),
                e.segment.as_str(),
                e.model.as_str(),
                e.model_digest.as_str(),
                e.preprocessing.as_str(),
            )
        })
        .collect();
    let reps: BTreeMap<_, _> = s
        .profile
        .representations
        .iter()
        .enumerate()
        .map(|(i, r)| (r.id.as_str(), i))
        .collect();
    ensure!(
        reps.len() == s.profile.representations.len(),
        "PLATFORM_DUPLICATE_REPRESENTATION"
    );
    let mut edges = Vec::new();
    let mut ref_count = 0;
    for (i, r) in s.profile.representations.iter().enumerate() {
        l.check(start)?;
        id(&r.id)?;
        index.reference(&r.owner, false)?;
        ensure!(!r.sources.is_empty(), "PLATFORM_REPRESENTATION_SOURCES");
        let mut sources = BTreeSet::new();
        let mut source_keys = BTreeSet::new();
        let mut source_objects: BTreeMap<&Identity, BTreeSet<&str>> = BTreeMap::new();
        for source in &r.sources {
            ensure!(
                sources.insert(source) && source_keys.insert((&source.object, &source.revision)),
                "PLATFORM_DUPLICATE_SOURCE"
            );
            ref_count += 1;
            ensure!(ref_count <= l.relations, "PLATFORM_REFERENCE_LIMIT");
            index.reference(source, true)?;
            source_objects
                .entry(&source.object)
                .or_default()
                .insert(source.revision.as_str());
        }
        let mut seen = BTreeSet::new();
        for parent in &r.depends_on {
            l.check(start)?;
            ensure!(edges.len() < l.nodes, "PLATFORM_EDGE_LIMIT");
            ensure!(
                seen.insert(parent),
                "PLATFORM_DUPLICATE_REPRESENTATION_PARENT"
            );
            edges.push((
                *reps
                    .get(parent.as_str())
                    .context("PLATFORM_REPRESENTATION_PARENT")?,
                i,
            ));
        }
        if let Some(t) = &r.transformation {
            id(&t.id)?;
            id(&t.version)?;
            digest(&t.parameters_sha256)?;
        }
        ensure!(
            r.kind == RepresentationKind::Original || r.transformation.is_some(),
            "PLATFORM_TRANSFORMATION"
        );
        if r.kind == RepresentationKind::Original {
            ensure!(
                r.sources.len() == 1
                    && r.sources[0] == r.owner
                    && r.depends_on.is_empty()
                    && r.transformation.is_none(),
                "PLATFORM_ORIGINAL_LINEAGE"
            );
        }
        match &r.output {
            Output::Original { source } => {
                ensure!(
                    r.kind == RepresentationKind::Original,
                    "PLATFORM_OUTPUT_KIND"
                );
                index.reference(source, false)?;
                ensure!(
                    *source == r.owner
                        && sources.contains(source)
                        && r.sources.len() == 1
                        && r.depends_on.is_empty()
                        && r.transformation.is_none(),
                    "PLATFORM_ORIGINAL_LINEAGE"
                );
                ensure!(
                    index.revisions[&(&source.object, source.revision.as_str())]
                        .original
                        .is_some(),
                    "PLATFORM_ORIGINAL_MISSING"
                );
            }
            Output::Record { source } => {
                ensure!(
                    r.kind == RepresentationKind::Relational,
                    "PLATFORM_OUTPUT_KIND"
                );
                index.reference(source, false)?;
                ensure!(sources.contains(source), "PLATFORM_OUTPUT_LINEAGE");
            }
            Output::Graph { relations } => {
                ensure!(
                    r.kind == RepresentationKind::Graph && !relations.is_empty(),
                    "PLATFORM_OUTPUT_KIND"
                );
                let mut seen = BTreeSet::new();
                for rel in relations {
                    ref_count += 1;
                    ensure!(
                        ref_count <= l.relations
                            && seen.insert(rel)
                            && relation_index.contains_key(rel),
                        "PLATFORM_GRAPH_REFERENCE"
                    );
                    let edge = relation_index[rel];
                    ensure!(
                        source_objects.contains_key(&edge.from)
                            && source_objects.contains_key(&edge.to),
                        "PLATFORM_GRAPH_LINEAGE"
                    );
                    for e in &edge.evidence {
                        l.check(start)?;
                        ref_count += 1;
                        ensure!(ref_count <= l.relations, "PLATFORM_REFERENCE_LIMIT");
                        ensure!(
                            source_objects.get(&e.source).is_some_and(|revs| e
                                .revision
                                .as_ref()
                                .is_none_or(|rev| revs.contains(rev.as_str()))),
                            "PLATFORM_GRAPH_LINEAGE"
                        );
                    }
                }
            }
            Output::Vector { key } => {
                for v in [
                    &key.revision,
                    &key.segment,
                    &key.model,
                    &key.model_digest,
                    &key.preprocessing,
                ] {
                    id(v)?;
                }
                ensure!(
                    r.kind == RepresentationKind::Vector
                        && vectors.contains(&(
                            &key.subject,
                            key.revision.as_str(),
                            key.segment.as_str(),
                            key.model.as_str(),
                            key.model_digest.as_str(),
                            key.preprocessing.as_str()
                        ))
                        && r.sources.iter().any(|v| !v.external
                            && v.object == key.subject
                            && v.revision == key.revision),
                    "PLATFORM_VECTOR_REFERENCE"
                );
            }
            Output::TrainingDataset { sha256 } => {
                ensure!(
                    r.kind == RepresentationKind::TrainingDataset && assets.contains(sha256),
                    "PLATFORM_TRAINING_REFERENCE"
                );
            }
            Output::History { revisions } => {
                ensure!(
                    r.kind == RepresentationKind::History && !revisions.is_empty(),
                    "PLATFORM_OUTPUT_KIND"
                );
                let mut seen = BTreeSet::new();
                for source in revisions {
                    ensure!(seen.insert(source), "PLATFORM_DUPLICATE_HISTORY_SOURCE");
                    ref_count += 1;
                    ensure!(ref_count <= l.relations, "PLATFORM_REFERENCE_LIMIT");
                    index.reference(source, false)?;
                    ensure!(sources.contains(source), "PLATFORM_OUTPUT_LINEAGE");
                }
            }
            Output::Unavailable { .. } => {}
        }
    }
    topological(reps.len(), edges.into_iter(), l, start)?;
    l.check(start)
}
fn bound(
    model: Source,
    origin: Origin,
    original_input: Option<Vec<u8>>,
    carrier_raw: Option<(usize, Raw)>,
    l: &Limits,
) -> Result<Snapshot> {
    let bounded = budget(l);
    let l = &bounded;
    let start = Instant::now();
    l.check(start)?;
    match &origin {
        Origin::File { sha256, .. } => digest(sha256)?,
        Origin::PortableMemorySnapshot {
            inventory_sha256,
            mapping_sha256,
            source_records,
            mapped_records,
            source_files,
        } => {
            digest(inventory_sha256)?;
            digest(mapping_sha256)?;
            ensure!(
                *mapped_records == model.profile.records.len()
                    && *mapped_records <= *source_records
                    && *source_records <= 100000
                    && *source_files > 0
                    && *source_files <= 4096,
                "PLATFORM_MAPPING_COUNTS"
            );
        }
    }
    validate_source(&model, &remaining(l, start)?)?;
    let raw = serde_json::to_vec(&model)?;
    ensure!(raw.len() <= l.input_bytes, "PLATFORM_INPUT_LIMIT");
    let snapshot = Snapshot {
        model,
        origin,
        model_sha256: sha256(&raw),
        original_input,
        carrier_raw,
    };
    snapshot.carrier(&remaining(l, start)?)?;
    l.check(start)?;
    Ok(snapshot)
}
/// Exact source/request bytes are binding data, never authentication or authority.
pub fn read_source(raw: &[u8], format: InputFormat, l: &Limits) -> Result<Snapshot> {
    let bounded = budget(l);
    let l = &bounded;
    let start = Instant::now();
    l.check(start)?;
    let snapshot = match format {
        InputFormat::SourceJson => bound(
            parse(raw, &remaining(l, start)?)?,
            Origin::File {
                format,
                sha256: sha256(raw),
            },
            Some(raw.to_vec()),
            None,
            &remaining(l, start)?,
        ),
        InputFormat::ExchangeJson => {
            let mut b = codecs::read_json(raw, &remaining(l, start)?)?;
            let position = b
                .extensions
                .iter()
                .position(|e| e.namespace == NAMESPACE)
                .context("PLATFORM_PROFILE_REQUIRED")?;
            let e = b.extensions.remove(position);
            ensure!(
                !e.required && e.raw.media_type == "application/json",
                "PLATFORM_EXTENSION"
            );
            let profile = parse(
                &crate::validate::decode(&e.raw.base64, l.decoded_bytes)?,
                &remaining(l, start)?,
            )?;
            bound(
                Source {
                    format: SOURCE_FORMAT.into(),
                    version: 0,
                    bundle: b,
                    profile,
                },
                Origin::File {
                    format,
                    sha256: sha256(raw),
                },
                Some(raw.to_vec()),
                Some((position, e.raw)),
                &remaining(l, start)?,
            )
        }
    }?;
    l.check(start)?;
    Ok(snapshot)
}
pub fn write_source(s: &Source, l: &Limits) -> Result<Vec<u8>> {
    let bounded = budget(l);
    let l = &bounded;
    let start = Instant::now();
    validate_source(s, &remaining(l, start)?)?;
    let bytes = serde_json::to_vec_pretty(s)?;
    ensure!(bytes.len() <= l.input_bytes, "PLATFORM_OUTPUT_LIMIT");
    l.check(start)?;
    Ok(bytes)
}
/// Binds explicit passive mappings to a caller-verified inventory. This pure API
/// cannot authenticate a filesystem or signer; the converter verifies that origin.
pub fn bind_mapped_snapshot(
    s: Source,
    inventory_sha256: &str,
    mapping_sha256: &str,
    source_records: usize,
    source_files: usize,
    l: &Limits,
) -> Result<Snapshot> {
    let mapped_records = s.profile.records.len();
    bound(
        s,
        Origin::PortableMemorySnapshot {
            inventory_sha256: inventory_sha256.into(),
            mapping_sha256: mapping_sha256.into(),
            source_records,
            mapped_records,
            source_files,
        },
        None,
        None,
        l,
    )
}

fn budget(l: &Limits) -> Limits {
    let d = Limits::default();
    let mut b = l.clone();
    b.input_bytes = b.input_bytes.min(d.input_bytes);
    b.decoded_bytes = b.decoded_bytes.min(d.decoded_bytes);
    b.objects = b.objects.min(d.objects);
    b.relations = b.relations.min(d.relations);
    b.nodes = b.nodes.min(d.nodes);
    b.depth = b.depth.min(d.depth);
    b.string_bytes = b.string_bytes.min(d.string_bytes);
    b.duration = b.duration.min(std::time::Duration::from_secs(30));
    b
}

fn remaining(l: &Limits, start: Instant) -> Result<Limits> {
    l.check(start)?;
    let mut r = l.clone();
    r.duration = r
        .duration
        .checked_sub(start.elapsed())
        .context("PLATFORM_DEADLINE")?;
    Ok(r)
}
