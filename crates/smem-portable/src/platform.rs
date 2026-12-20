//! Explicit passive bridge. The chosen PortableMemory directory is read once;
//! mappings are caller statements, never inferred source authority or native types.
use anyhow::{Context, Result, ensure};
use schall_smem_exchange::{self as ex, Limits, Raw, Value, platform as p};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    time::{Duration, Instant},
};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub path: String,
    pub line: usize,
    pub original_sha256: String,
    pub object: ex::Identity,
    pub kind: p::PlatformKind,
    pub revision_id: String,
    pub representation_id: String,
    pub text_field: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mapping {
    pub format: String,
    pub version: u32,
    pub source_inventory_sha256: String,
    pub platform_id: String,
    pub adapter_id: String,
    pub adapter_version: String,
    pub entries: Vec<Entry>,
}
pub fn read_file(path: &Path, l: &Limits) -> Result<Vec<u8>> {
    crate::io::read_bytes(path, l)
}
pub fn read_source(format: &str, path: &Path, l: &Limits) -> Result<p::Snapshot> {
    let f = match format {
        "source-json" => p::InputFormat::SourceJson,
        "exchange-json" => p::InputFormat::ExchangeJson,
        _ => anyhow::bail!("PLATFORM_EXPLICIT_FORMAT_REQUIRED"),
    };
    p::read_source(&read_file(path, l)?, f, l)
}
pub fn read_portable(root: &Path, mapping_bytes: &[u8], limits: &Limits) -> Result<p::Snapshot> {
    let start = Instant::now();
    let mut l = limits.clone();
    l.input_bytes = l.input_bytes.min(64 * 1024 * 1024);
    l.decoded_bytes = l.decoded_bytes.min(64 * 1024 * 1024);
    l.objects = l.objects.min(100000);
    l.relations = l.relations.min(200000);
    l.nodes = l.nodes.min(1000000);
    l.depth = l.depth.min(32);
    l.duration = l.duration.min(Duration::from_secs(30));
    let l = &l;
    ex::lexical::parse(mapping_bytes, l)?;
    let m: Mapping = serde_json::from_slice(mapping_bytes)
        .map_err(|_| anyhow::anyhow!("PLATFORM_MAPPING_SHAPE"))?;
    ensure!(
        m.format == "smem.platform-portable-map/0" && m.version == 0,
        "PLATFORM_MAPPING_VERSION"
    );
    ensure!(
        !m.entries.is_empty() && m.entries.len() <= l.objects,
        "PLATFORM_MAPPING_LIMIT"
    );
    let mut read_limits = l.clone();
    read_limits.duration = read_limits
        .duration
        .checked_sub(start.elapsed())
        .context("PLATFORM_MAPPING_DEADLINE")?;
    let view = crate::portable_memory_view::read(root, &read_limits)?;
    ensure!(
        view.archive.report.status != "blocked",
        "PLATFORM_SOURCE_BLOCKED"
    );
    ensure!(
        m.source_inventory_sha256 == view.inspection.inventory_sha256,
        "PLATFORM_MAPPING_INVENTORY"
    );
    let records: BTreeMap<_, _> = view
        .archive
        .records
        .iter()
        .map(|r| ((r.locator.path.as_str(), r.locator.line), r))
        .collect();
    let mut seen = BTreeSet::new();
    let mut bundle = ex::Bundle::default();
    let mut profile = p::Profile {
        format: p::PROFILE_FORMAT.into(),
        version: 0,
        platform_id: m.platform_id,
        adapter_id: m.adapter_id,
        adapter_version: m.adapter_version,
        records: vec![],
        dependencies: vec![],
        representations: vec![],
    };
    let mut scopes = BTreeSet::new();
    for e in m.entries {
        l.check(start)?;
        ensure!(
            e.kind != p::PlatformKind::TestResult,
            "PLATFORM_MAPPING_TEST_CLAIMS_REQUIRED"
        );
        ensure!(
            seen.insert((e.path.clone(), e.line)),
            "PLATFORM_MAPPING_DUPLICATE"
        );
        let r = records
            .get(&(e.path.as_str(), e.line))
            .context("PLATFORM_MAPPING_LOCATOR")?;
        ensure!(
            r.original_sha256 == e.original_sha256,
            "PLATFORM_MAPPING_RECORD_HASH"
        );
        ensure!(
            !matches!(
                r.payload,
                ex::portable_memory::Payload::Invalid | ex::portable_memory::Payload::Opaque(_)
            ),
            "PLATFORM_MAPPING_TYPED_ONLY"
        );
        let raw = view
            .archive
            .original_record(r)
            .context("PLATFORM_MAPPING_BYTES")?;
        let data = ex::lexical::parse(raw, l)?;
        let text = if let Some(field) = e.text_field {
            match &data {
                Value::Object(o) => match o.get(&field) {
                    Some(Value::Text(s)) => Some(s.clone()),
                    _ => anyhow::bail!("PLATFORM_MAPPING_TEXT_FIELD"),
                },
                _ => anyhow::bail!("PLATFORM_MAPPING_RECORD"),
            }
        } else {
            None
        };
        scopes.insert((e.object.namespace.clone(), e.object.scope.clone()));
        let reference = p::RevisionRef {
            object: e.object.clone(),
            revision: e.revision_id.clone(),
            external: false,
        };
        bundle.objects.push(ex::Object {
            id: e.object.clone(),
            kind: e.kind.core_kind(),
            title: String::new(),
            current: e.revision_id.clone(),
            revisions: vec![ex::Revision {
                id: e.revision_id.clone(),
                original: Some(Raw::new("application/json", raw)),
                text,
                data: Some(data),
                times: BTreeMap::new(),
                provenance: vec![],
            }],
            fields: BTreeMap::from([("portable_memory_kind".into(), Value::Text(r.kind.clone()))]),
            attachments: vec![],
        });
        profile.records.push(p::Record {
            object: e.object,
            kind: e.kind,
            ancestry: vec![p::Parents {
                revision: e.revision_id,
                parents: vec![],
            }],
            test_claims: vec![],
        });
        profile.representations.push(p::Representation {
            id: e.representation_id,
            owner: reference.clone(),
            kind: p::RepresentationKind::Original,
            sources: vec![reference.clone()],
            depends_on: vec![],
            transformation: None,
            output: p::Output::Original { source: reference },
        });
    }
    bundle.scopes = scopes
        .into_iter()
        .map(|(namespace, scope)| ex::Scope {
            namespace,
            scope,
            complete: false,
            deletion_semantics: false,
        })
        .collect();
    let mut rest = l.clone();
    rest.duration = rest
        .duration
        .checked_sub(start.elapsed())
        .context("PLATFORM_MAPPING_DEADLINE")?;
    p::bind_mapped_snapshot(
        p::Source {
            format: p::SOURCE_FORMAT.into(),
            version: 0,
            bundle,
            profile,
        },
        &view.inspection.inventory_sha256,
        &ex::sha256(mapping_bytes),
        view.archive.records.len(),
        view.archive.files().len(),
        &rest,
    )
}
