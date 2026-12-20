use crate::*;
use anyhow::{Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{collections::BTreeMap, io::Read, time::Instant};
const MARKER: &str = "\n<!-- smem.markdown/1\n";
pub fn read_bounded(mut input: impl Read, l: &Limits) -> Result<Vec<u8>> {
    let start = Instant::now();
    let mut bytes = Vec::new();
    let mut buffer = [0; 65536];
    loop {
        l.check(start)?;
        let n = input.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        ensure!(
            bytes.len().saturating_add(n) <= l.input_bytes,
            "EXCHANGE_INPUT_LIMIT"
        );
        bytes.extend_from_slice(&buffer[..n]);
    }
    Ok(bytes)
}
pub fn read_json(input: impl Read, l: &Limits) -> Result<Bundle> {
    let bytes = read_bounded(input, l)?;
    let mut wire = l.clone();
    wire.depth = l.depth.saturating_mul(3).saturating_add(16).min(96);
    crate::lexical::parse(&bytes, &wire)?;
    let b: Bundle =
        serde_json::from_slice(&bytes).map_err(|_| anyhow::anyhow!("EXCHANGE_JSON_MODEL"))?;
    validate(&b, l)?;
    Ok(b)
}
pub fn read_json_document(input: impl Read, l: &Limits) -> Result<Bundle> {
    let bytes = read_bounded(input, l)?;
    let data = crate::lexical::parse(&bytes, l)?;
    let hash = sha256(&bytes);
    let id = Identity {
        namespace: "json.bytes/1".into(),
        scope: "document".into(),
        id: hash.clone(),
    };
    let mut b = Bundle::default();
    b.scopes.push(Scope {
        namespace: id.namespace.clone(),
        scope: id.scope.clone(),
        complete: false,
        deletion_semantics: false,
    });
    b.objects.push(Object {
        id,
        kind: Kind::Document,
        title: "JSON document".into(),
        current: hash.clone(),
        revisions: vec![Revision {
            id: hash,
            original: Some(Raw::new("application/json", &bytes)),
            text: None,
            data: Some(data),
            times: BTreeMap::new(),
            provenance: vec![],
        }],
        fields: BTreeMap::new(),
        attachments: vec![],
    });
    validate(&b, l)?;
    Ok(b)
}
pub fn write_json(b: &Bundle, l: &Limits) -> Result<Vec<u8>> {
    validate(b, l)?;
    let mut bytes = serde_json::to_vec_pretty(b)?;
    bytes.push(b'\n');
    ensure!(bytes.len() <= l.input_bytes, "EXCHANGE_OUTPUT_LIMIT");
    Ok(bytes)
}
pub fn model_hash(b: &Bundle, l: &Limits) -> Result<String> {
    Ok(sha256(&write_json(b, l)?))
}
pub fn report(adapter: &str, source: &[u8], b: &Bundle, l: &Limits) -> Result<Report> {
    Ok(Report {
        adapter: adapter.into(),
        version: 1,
        source_sha256: sha256(source),
        model_sha256: model_hash(b, l)?,
        lossless: true,
        objects: b.objects.len(),
        relations: b.relations.len(),
        notices: vec![],
    })
}
fn fence(s: &str) -> String {
    let mut largest = 0;
    let mut n = 0;
    for c in s.chars() {
        if c == '`' {
            n += 1;
            largest = largest.max(n);
        } else {
            n = 0;
        }
    }
    "`".repeat((largest + 1).max(3))
}
fn body(b: &Bundle, l: &Limits) -> Result<String> {
    let start = Instant::now();
    let mut s = String::from(
        "# S-Mem semantic Markdown\n\nProfile: smem.markdown/1. Data blocks are inert text.\n",
    );
    for o in &b.objects {
        l.check(start)?;
        let identity = sha256(&serde_json::to_vec(&o.id)?);
        s += &format!("\n## Object {}\n\n", identity);
        let title = o.title.clone();
        let f = fence(&title);
        s += &format!("{f}text\n{title}\n{f}\n");
        let metadata = serde_json::to_string_pretty(&o.fields)?;
        let f = fence(&metadata);
        s += &format!("\n{f}json\n{metadata}\n{f}\n");
        for r in &o.revisions {
            let rev = serde_json::to_string(&r.id)?;
            let f = fence(&rev);
            s += &format!("\n{f}text\nRevision {rev}\n{f}\n");
            if let Some(data) = &r.data {
                let text = serde_json::to_string_pretty(data)?;
                let f = fence(&text);
                s += &format!("\n{f}json\n{text}\n{f}\n");
            }
            if let Some(text) = &r.text {
                let f = fence(text);
                s += &format!("\n{f}text\n{text}\n{f}\n");
            }
        }
        ensure!(s.len() <= l.input_bytes, "EXCHANGE_OUTPUT_LIMIT");
    }
    Ok(s)
}
pub fn write_markdown(b: &Bundle, l: &Limits) -> Result<Vec<u8>> {
    validate(b, l)?;
    let view = body(b, l)?;
    let payload = STANDARD.encode(write_json(b, l)?);
    let out = format!(
        "{view}{MARKER}{}\n{}\n-->\n",
        sha256(view.as_bytes()),
        payload
    );
    ensure!(out.len() <= l.input_bytes, "EXCHANGE_OUTPUT_LIMIT");
    Ok(out.into_bytes())
}
pub fn read_markdown(input: impl Read, l: &Limits) -> Result<Bundle> {
    let bytes = read_bounded(input, l)?;
    let text =
        std::str::from_utf8(&bytes).map_err(|_| anyhow::anyhow!("EXCHANGE_MARKDOWN_UTF8"))?;
    if let Some((view, tail)) = text.rsplit_once(MARKER) {
        let lines: Vec<_> = tail.split('\n').collect();
        ensure!(
            lines.len() == 4
                && lines[2] == "-->"
                && lines[3].is_empty()
                && crate::validate::digest(lines[0])
                && sha256(view.as_bytes()) == lines[0],
            "EXCHANGE_MARKDOWN_BINDING"
        );
        let raw = crate::validate::decode(lines[1], l.input_bytes)?;
        let b = read_json(raw.as_slice(), l)?;
        ensure!(body(&b, l)? == view, "EXCHANGE_MARKDOWN_STALE_VIEW");
        Ok(b)
    } else {
        ensure!(
            !text.contains("smem.markdown/") && !text.contains(MARKER.trim()),
            "EXCHANGE_MARKDOWN_PROFILE"
        );
        let hash = sha256(&bytes);
        let id = Identity {
            namespace: "markdown.bytes/1".into(),
            scope: "document".into(),
            id: hash.clone(),
        };
        let title = text
            .lines()
            .find_map(|s| s.strip_prefix("# "))
            .unwrap_or("Markdown document")
            .to_owned();
        let mut b = Bundle::default();
        b.scopes.push(Scope {
            namespace: id.namespace.clone(),
            scope: id.scope.clone(),
            complete: false,
            deletion_semantics: false,
        });
        b.objects.push(Object {
            id,
            kind: Kind::Document,
            title,
            current: hash.clone(),
            revisions: vec![Revision {
                id: hash,
                original: Some(Raw::new("text/markdown; charset=utf-8", &bytes)),
                text: Some(text.into()),
                data: None,
                times: BTreeMap::new(),
                provenance: vec![],
            }],
            fields: BTreeMap::new(),
            attachments: vec![],
        });
        validate(&b, l)?;
        Ok(b)
    }
}
