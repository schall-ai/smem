//! Explicit line profiles. No automatic foreign-domain inference or incremental append.
use crate::*;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, io::Read, time::Instant};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    format: String,
    version: u32,
    required: Vec<String>,
    scopes: Vec<Scope>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct End {
    counts: [usize; 5],
    prefix_sha256: String,
    model_sha256: String,
}
#[derive(Serialize, Deserialize)]
#[serde(
    tag = "record",
    content = "data",
    rename_all = "snake_case",
    deny_unknown_fields
)]
enum Record {
    Header(Header),
    Object(Object),
    Relation(Relation),
    Attachment(Attachment),
    Embedding(Embedding),
    Extension(Extension),
    End(End),
}
fn counts(b: &Bundle) -> [usize; 5] {
    [
        b.objects.len(),
        b.relations.len(),
        b.attachments.len(),
        b.embeddings.len(),
        b.extensions.len(),
    ]
}
fn line(out: &mut Vec<u8>, r: &Record, l: &Limits) -> Result<()> {
    let bytes = serde_json::to_vec(r)?;
    ensure!(
        out.len().saturating_add(bytes.len()).saturating_add(1) <= l.input_bytes,
        "JSONL_OUTPUT_LIMIT"
    );
    out.extend(bytes);
    out.push(b'\n');
    Ok(())
}
pub fn write(b: &Bundle, l: &Limits) -> Result<Vec<u8>> {
    let start = Instant::now();
    validate(b, l)?;
    let mut out = Vec::new();
    line(
        &mut out,
        &Record::Header(Header {
            format: "smem.jsonl/1".into(),
            version: 1,
            required: b.required.clone(),
            scopes: b.scopes.clone(),
        }),
        l,
    )?;
    for r in b
        .objects
        .iter()
        .cloned()
        .map(Record::Object)
        .chain(b.relations.iter().cloned().map(Record::Relation))
        .chain(b.attachments.iter().cloned().map(Record::Attachment))
        .chain(b.embeddings.iter().cloned().map(Record::Embedding))
        .chain(b.extensions.iter().cloned().map(Record::Extension))
    {
        l.check(start)?;
        line(&mut out, &r, l)?;
    }
    let end = End {
        counts: counts(b),
        prefix_sha256: sha256(&out),
        model_sha256: codecs::model_hash(b, l)?,
    };
    line(&mut out, &Record::End(end), l)?;
    l.check(start)?;
    Ok(out)
}
pub fn read(input: impl Read, l: &Limits) -> Result<Bundle> {
    let start = Instant::now();
    let raw = codecs::read_bounded(input, l)?;
    ensure!(
        raw.ends_with(b"\n") && !raw.starts_with(b"\xef\xbb\xbf"),
        "JSONL_FRAMING"
    );
    let mut b = Bundle::default();
    let mut offset = 0;
    let mut phase = 0;
    let mut ended = false;
    let mut wire = l.clone();
    wire.depth = 96;
    for (n, line) in raw.split_inclusive(|c| *c == b'\n').enumerate() {
        l.check(start)?;
        ensure!(!ended && n <= l.nodes, "JSONL_RECORD_LIMIT");
        let value = line.strip_suffix(b"\n").context("JSONL_FRAMING")?;
        ensure!(
            !value.iter().all(u8::is_ascii_whitespace),
            "JSONL_EMPTY_LINE"
        );
        lexical::parse(value, &wire)?;
        let record: Record = serde_json::from_slice(value)?;
        match record {
            Record::Header(h) => {
                ensure!(
                    n == 0 && h.format == "smem.jsonl/1" && h.version == 1,
                    "JSONL_HEADER"
                );
                b.required = h.required;
                b.scopes = h.scopes;
            }
            Record::End(e) => {
                ensure!(
                    n > 0 && e.counts == counts(&b) && e.prefix_sha256 == sha256(&raw[..offset]),
                    "JSONL_END"
                );
                validate(&b, l)?;
                ensure!(
                    e.model_sha256 == codecs::model_hash(&b, l)?,
                    "JSONL_MODEL_HASH"
                );
                ended = true;
            }
            other => {
                ensure!(n > 0, "JSONL_HEADER");
                let p = match &other {
                    Record::Object(_) => 1,
                    Record::Relation(_) => 2,
                    Record::Attachment(_) => 3,
                    Record::Embedding(_) => 4,
                    Record::Extension(_) => 5,
                    _ => unreachable!(),
                };
                ensure!(p >= phase, "JSONL_ORDER");
                phase = p;
                match other {
                    Record::Object(v) => b.objects.push(v),
                    Record::Relation(v) => b.relations.push(v),
                    Record::Attachment(v) => b.attachments.push(v),
                    Record::Embedding(v) => b.embeddings.push(v),
                    Record::Extension(v) => b.extensions.push(v),
                    _ => unreachable!(),
                }
            }
        }
        offset += line.len();
    }
    ensure!(ended, "JSONL_TRUNCATED");
    l.check(start)?;
    Ok(b)
}
/// Import one explicit JSON value per line, preserving every physical line including CRLF.
pub fn read_documents(input: impl Read, l: &Limits) -> Result<Bundle> {
    let start = Instant::now();
    let raw = codecs::read_bounded(input, l)?;
    ensure!(
        !raw.is_empty() && !raw.starts_with(b"\xef\xbb\xbf"),
        "JSONL_DOCUMENT_FRAMING"
    );
    let mut b = Bundle::default();
    let scope = sha256(&raw);
    b.scopes.push(Scope {
        namespace: "jsonl.document/1".into(),
        scope: scope.clone(),
        complete: false,
        deletion_semantics: false,
    });
    for (n, line) in raw.split_inclusive(|c| *c == b'\n').enumerate() {
        l.check(start)?;
        ensure!(n < l.objects, "JSONL_DOCUMENT_LIMIT");
        let data = lexical::parse(line, l)?;
        let hash = sha256(line);
        b.objects.push(Object {
            id: Identity {
                namespace: "jsonl.document/1".into(),
                scope: scope.clone(),
                id: (n + 1).to_string(),
            },
            kind: Kind::Document,
            title: format!("JSONL line {}", n + 1),
            current: hash.clone(),
            revisions: vec![Revision {
                id: hash,
                original: Some(Raw::new("application/json", line)),
                text: None,
                data: Some(data),
                times: BTreeMap::new(),
                provenance: vec![],
            }],
            fields: BTreeMap::from([("jsonl.line".into(), Value::Integer((n + 1).to_string()))]),
            attachments: vec![],
        });
    }
    validate(&b, l)?;
    Ok(b)
}
