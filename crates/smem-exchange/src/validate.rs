use crate::*;
use anyhow::{Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Instant,
};
pub fn digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
pub fn decode(s: &str, limit: usize) -> Result<Vec<u8>> {
    ensure!(
        s.len() <= limit.saturating_add(2) / 3 * 4,
        "EXCHANGE_BINARY_LIMIT"
    );
    let b = STANDARD
        .decode(s)
        .map_err(|_| anyhow::anyhow!("EXCHANGE_BASE64"))?;
    ensure!(
        b.len() <= limit && STANDARD.encode(&b) == s,
        "EXCHANGE_BASE64"
    );
    Ok(b)
}
pub fn validate(b: &Bundle, l: &Limits) -> Result<()> {
    let start = Instant::now();
    l.check(start)?;
    ensure!(b.format == FORMAT && b.version == 1, "EXCHANGE_VERSION");
    let mut caps = BTreeSet::new();
    for c in &b.required {
        ensure!(
            (CAPABILITIES.contains(&c.as_str()) || c == NATIVE_ROUNDTRIP_CAPABILITY)
                && caps.insert(c),
            "EXCHANGE_REQUIRED_CAPABILITY"
        );
    }
    ensure!(
        caps.contains(&"identity/1".to_string()) && caps.contains(&"content/1".to_string()),
        "EXCHANGE_REQUIRED_CORE"
    );
    ensure!(
        b.scopes.len() <= l.objects
            && b.objects.len() <= l.objects
            && b.relations.len() <= l.relations
            && b.attachments.len() <= l.objects
            && b.embeddings.len() <= l.objects
            && b.extensions.len() <= l.objects,
        "EXCHANGE_RECORD_LIMIT"
    );
    let mut scopes = BTreeSet::new();
    for s in &b.scopes {
        for v in [&s.namespace, &s.scope] {
            ensure!(
                !v.is_empty() && v.len() <= 1024 && !v.chars().any(char::is_control),
                "EXCHANGE_IDENTITY"
            );
        }
        ensure!(
            !s.deletion_semantics && scopes.insert((&s.namespace, &s.scope)),
            "EXCHANGE_SCOPE"
        );
    }
    let mut ids = BTreeMap::new();
    let mut budget = Budget {
        limits: l,
        nodes: 0,
        bytes: 0,
        start,
    };
    for o in &b.objects {
        budget.identity(&o.id)?;
        ensure!(
            scopes.contains(&(&o.id.namespace, &o.id.scope)),
            "EXCHANGE_SCOPE"
        );
        ensure!(
            ids.insert(o.id.clone(), BTreeSet::<String>::new())
                .is_none(),
            "EXCHANGE_DUPLICATE_ID"
        );
        budget.text(&o.title)?;
        ensure!(
            !o.revisions.is_empty() && o.revisions.len() <= l.objects,
            "EXCHANGE_REVISION_LIMIT"
        );
        let mut revisions = BTreeSet::new();
        for r in &o.revisions {
            budget.node()?;
            budget.text(&r.id)?;
            ensure!(
                !r.id.is_empty() && revisions.insert(&r.id),
                "EXCHANGE_REVISION"
            );
            if let Some(raw) = &r.original {
                budget.raw(raw)?;
            }
            if let Some(t) = &r.text {
                budget.text(t)?;
            }
            if let Some(v) = &r.data {
                budget.value(v, 0)?;
            }
            for (name, t) in &r.times {
                budget.text(name)?;
                ensure!(
                    ["unix_seconds", "iso8601", "source"].contains(&t.unit.as_str()),
                    "EXCHANGE_TIME_UNIT"
                );
                budget.value(&t.value, 0)?;
            }
            for e in &r.provenance {
                budget.evidence(e)?;
            }
        }
        ensure!(revisions.contains(&o.current), "EXCHANGE_CURRENT_REVISION");
        ids.insert(o.id.clone(), revisions.into_iter().cloned().collect());
        for (k, v) in &o.fields {
            budget.text(k)?;
            budget.value(v, 0)?;
        }
    }
    let mut assets = BTreeSet::new();
    for a in &b.attachments {
        ensure!(
            digest(&a.sha256) && assets.insert(&a.sha256) && a.bytes <= l.decoded_bytes as u64,
            "EXCHANGE_ATTACHMENT"
        );
        budget.text(&a.media_type)?;
        ensure!(
            !a.media_type.is_empty() && a.omitted == a.data.is_none(),
            "EXCHANGE_ATTACHMENT_STATE"
        );
        if let Some(data) = &a.data {
            let raw = decode(data, l.decoded_bytes)?;
            budget.add(raw.len())?;
            ensure!(
                raw.len() as u64 == a.bytes && sha256(&raw) == a.sha256,
                "EXCHANGE_ATTACHMENT_HASH"
            );
        }
        if let Some(s) = &a.external {
            budget.text(s)?;
        }
    }
    for o in &b.objects {
        for a in &o.attachments {
            budget.node()?;
            ensure!(assets.contains(a), "EXCHANGE_ATTACHMENT_REFERENCE");
        }
        for r in &o.revisions {
            for e in &r.provenance {
                l.check(start)?;
                check_evidence(e, &ids)?;
            }
        }
    }
    let mut rels = BTreeSet::new();
    for r in &b.relations {
        budget.identity(&r.id)?;
        budget.identity(&r.from)?;
        budget.identity(&r.to)?;
        ensure!(
            rels.insert(&r.id) && !r.predicate.is_empty(),
            "EXCHANGE_RELATION_ID"
        );
        budget.text(&r.predicate)?;
        budget.value(&r.data, 0)?;
        if !r.unresolved {
            ensure!(
                ids.contains_key(&r.from) && ids.contains_key(&r.to),
                "EXCHANGE_DANGLING_RELATION"
            );
        }
        for e in &r.evidence {
            budget.evidence(e)?;
            check_evidence(e, &ids)?;
        }
    }
    let mut vectors = BTreeSet::new();
    for e in &b.embeddings {
        budget.identity(&e.subject)?;
        for s in [
            &e.revision,
            &e.segment,
            &e.model,
            &e.model_digest,
            &e.preprocessing,
        ] {
            budget.text(s)?;
        }
        ensure!(
            vectors.insert((
                &e.subject,
                &e.revision,
                &e.segment,
                &e.model,
                &e.model_digest,
                &e.preprocessing
            )),
            "EXCHANGE_DUPLICATE_EMBEDDING"
        );
        let o = ids
            .get(&e.subject)
            .ok_or_else(|| anyhow::anyhow!("EXCHANGE_EMBEDDING_SUBJECT"))?;
        ensure!(
            o.contains(&e.revision)
                && e.dimension > 0
                && e.dimension <= 65536
                && e.encoding == "f32le"
                && !e.model.is_empty()
                && !e.model_digest.is_empty(),
            "EXCHANGE_EMBEDDING_PROFILE"
        );
        let data = decode(&e.base64, l.decoded_bytes)?;
        budget.add(data.len())?;
        ensure!(
            data.len() == e.dimension as usize * 4,
            "EXCHANGE_EMBEDDING_DIMENSION"
        );
        for a in data.as_chunks::<4>().0 {
            ensure!(
                f32::from_le_bytes(*a).is_finite(),
                "EXCHANGE_EMBEDDING_VALUE"
            );
        }
    }
    let mut extensions = BTreeSet::new();
    for e in &b.extensions {
        ensure!(
            extensions.insert(&e.namespace),
            "EXCHANGE_DUPLICATE_EXTENSION"
        );
        ensure!(
            !e.required && !e.namespace.is_empty(),
            "EXCHANGE_REQUIRED_EXTENSION"
        );
        budget.text(&e.namespace)?;
        budget.raw(&e.raw)?;
    }
    l.check(start)
}
fn check_evidence(e: &Evidence, ids: &BTreeMap<Identity, BTreeSet<String>>) -> Result<()> {
    if !e.unresolved {
        let o = ids
            .get(&e.source)
            .ok_or_else(|| anyhow::anyhow!("EXCHANGE_EVIDENCE_REFERENCE"))?;
        if let Some(rev) = &e.revision {
            ensure!(o.contains(rev), "EXCHANGE_EVIDENCE_REVISION");
        }
    }
    Ok(())
}
struct Budget<'a> {
    limits: &'a Limits,
    nodes: usize,
    bytes: usize,
    start: Instant,
}
impl Budget<'_> {
    fn node(&mut self) -> Result<()> {
        self.limits.check(self.start)?;
        self.nodes += 1;
        ensure!(self.nodes <= self.limits.nodes, "EXCHANGE_NODE_LIMIT");
        Ok(())
    }
    fn add(&mut self, n: usize) -> Result<()> {
        self.limits.check(self.start)?;
        self.bytes = self
            .bytes
            .checked_add(n)
            .ok_or_else(|| anyhow::anyhow!("EXCHANGE_TOTAL_LIMIT"))?;
        ensure!(
            self.bytes <= self.limits.decoded_bytes,
            "EXCHANGE_TOTAL_LIMIT"
        );
        Ok(())
    }
    fn text(&mut self, s: &str) -> Result<()> {
        ensure!(s.len() <= self.limits.string_bytes, "EXCHANGE_STRING_LIMIT");
        self.add(s.len())
    }
    fn identity(&mut self, i: &Identity) -> Result<()> {
        for s in [&i.namespace, &i.scope, &i.id] {
            ensure!(
                !s.is_empty() && s.len() <= 1024 && !s.chars().any(char::is_control),
                "EXCHANGE_IDENTITY"
            );
            self.text(s)?;
        }
        Ok(())
    }
    fn raw(&mut self, r: &Raw) -> Result<()> {
        self.text(&r.media_type)?;
        let data = decode(&r.base64, self.limits.decoded_bytes)?;
        self.add(data.len())?;
        ensure!(
            !r.media_type.is_empty() && digest(&r.sha256) && sha256(&data) == r.sha256,
            "EXCHANGE_RAW_HASH"
        );
        Ok(())
    }
    fn evidence(&mut self, e: &Evidence) -> Result<()> {
        self.node()?;
        self.identity(&e.source)?;
        self.text(&e.locator)?;
        if let Some(r) = &e.revision {
            self.text(r)?;
        }
        Ok(())
    }
    fn value(&mut self, v: &Value, d: usize) -> Result<()> {
        ensure!(d <= self.limits.depth, "EXCHANGE_DEPTH");
        self.node()?;
        match v {
            Value::Text(s) => self.text(s)?,
            Value::Integer(s) => {
                self.text(s)?;
                ensure!(
                    crate::lexical::number(s) && !s.contains(['.', 'e', 'E']),
                    "EXCHANGE_INTEGER"
                );
            }
            Value::Decimal(s) => {
                self.text(s)?;
                ensure!(crate::lexical::number(s), "EXCHANGE_DECIMAL");
            }
            Value::Float64(s) => {
                ensure!(
                    s.len() == 16
                        && s.bytes()
                            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
                    "EXCHANGE_FLOAT"
                );
                let n = u64::from_str_radix(s, 16)?;
                ensure!(f64::from_bits(n).is_finite(), "EXCHANGE_FLOAT");
            }
            Value::Binary(s) => {
                let raw = decode(s, self.limits.decoded_bytes)?;
                self.add(raw.len())?;
            }
            Value::Array(a) => {
                for v in a {
                    self.value(v, d + 1)?;
                }
            }
            Value::Object(m) => {
                for (k, v) in m {
                    self.text(k)?;
                    self.value(v, d + 1)?;
                }
            }
            _ => self.add(1)?,
        }
        Ok(())
    }
}
