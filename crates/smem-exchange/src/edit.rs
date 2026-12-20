//! Explicit append-only semantic revisions. No native-record or authority editing.
use crate::{codecs, *};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, time::Instant};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldEdit {
    pub key: String,
    pub expected: Option<Value>,
    pub value: Option<Value>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectEdit {
    pub id: Identity,
    pub expected_current: String,
    pub title: Option<String>,
    pub fields: Vec<FieldEdit>,
    pub text: Option<String>,
    pub data: Option<Value>,
    pub note: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub version: u32,
    pub edits: Vec<ObjectEdit>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub id: Identity,
    pub before: String,
    pub after: String,
    pub components: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub format: String,
    pub source_sha256: String,
    pub request_sha256: String,
    pub before_sha256: String,
    pub result_sha256: String,
    pub changes: Vec<Change>,
    pub plan_id: String,
}
pub fn ordinary(b: &Bundle) -> Result<()> {
    ensure!(
        !b.required.iter().any(|c| c == NATIVE_ROUNDTRIP_CAPABILITY)
            && !b
                .extensions
                .iter()
                .any(|e| e.namespace == "smem.native.semantic/1")
            && !b
                .objects
                .iter()
                .any(|o| o.fields.contains_key("native.record/1")),
        "EDIT_NATIVE_MAPPING_REQUIRED"
    );
    Ok(())
}
pub fn digest<T: Serialize>(v: &T) -> Result<String> {
    Ok(sha256(&serde_json::to_vec(v)?))
}
fn build(b: &Bundle, r: &Request, source_sha: &str, l: &Limits) -> Result<(Bundle, Plan)> {
    let start = Instant::now();
    validate(b, l)?;
    ordinary(b)?;
    ensure!(
        crate::validate::digest(source_sha) && r.version == 1 && r.edits.len() <= l.objects,
        "EDIT_REQUEST"
    );
    let request_sha = digest(r)?;
    let mut result = b.clone();
    let mut seen = BTreeSet::new();
    let mut changes = Vec::new();
    for edit in &r.edits {
        l.check(start)?;
        ensure!(
            seen.insert(&edit.id) && edit.note.len() <= l.string_bytes,
            "EDIT_REQUEST"
        );
        let o = result
            .objects
            .iter_mut()
            .find(|o| o.id == edit.id)
            .context("EDIT_OBJECT_MISSING")?;
        ensure!(o.current == edit.expected_current, "EDIT_STALE_REVISION");
        let current = o
            .revisions
            .iter()
            .find(|v| v.id == o.current)
            .context("EDIT_CURRENT")?
            .clone();
        let before = o.clone();
        let mut components = Vec::new();
        if let Some(title) = &edit.title
            && &o.title != title {
                o.title = title.clone();
                components.push("title".into());
            }
        let mut fields = BTreeSet::new();
        for f in &edit.fields {
            ensure!(fields.insert(&f.key), "EDIT_DUPLICATE_FIELD");
            ensure!(
                o.fields.get(&f.key) == f.expected.as_ref(),
                "EDIT_STALE_FIELD"
            );
            if f.value.as_ref() != o.fields.get(&f.key) {
                match &f.value {
                    Some(v) => {
                        o.fields.insert(f.key.clone(), v.clone());
                    }
                    None => {
                        o.fields.remove(&f.key);
                    }
                }
                components.push(format!("field:{}", f.key));
            }
        }
        let text = edit.text.clone().or(current.text.clone());
        let data = edit.data.clone().or(current.data.clone());
        if text != current.text {
            components.push("text".into());
        }
        if data != current.data {
            components.push("data".into());
        }
        if components.is_empty() {
            continue;
        }
        let id = format!(
            "edit:{}",
            digest(&(
                "smem.semantic.edit/1",
                &before.id,
                &before.current,
                &o.title,
                &o.fields,
                &text,
                &data,
                &edit.note
            ))?
        );
        ensure!(
            !o.revisions.iter().any(|v| v.id == id),
            "EDIT_REVISION_COLLISION"
        );
        let mut provenance = current.provenance;
        provenance.push(Evidence {
            source: o.id.clone(),
            revision: Some(before.current.clone()),
            locator: format!("smem.semantic.edit/1:{request_sha}"),
            unresolved: false,
        });
        o.revisions.push(Revision {
            id: id.clone(),
            original: None,
            text,
            data,
            times: current.times,
            provenance,
        });
        o.current = id.clone();
        changes.push(Change {
            id: o.id.clone(),
            before: before.current,
            after: id,
            components,
        });
    }
    validate(&result, l)?;
    let mut plan = Plan {
        format: "smem.semantic.edit-plan/1".into(),
        source_sha256: source_sha.into(),
        request_sha256: request_sha,
        before_sha256: codecs::model_hash(b, l)?,
        result_sha256: codecs::model_hash(&result, l)?,
        changes,
        plan_id: String::new(),
    };
    plan.plan_id = digest(&plan)?;
    l.check(start)?;
    Ok((result, plan))
}
pub fn plan(b: &Bundle, r: &Request, source_sha: &str, l: &Limits) -> Result<Plan> {
    Ok(build(b, r, source_sha, l)?.1)
}
pub fn apply(
    b: &Bundle,
    r: &Request,
    source_sha: &str,
    reviewed: &Plan,
    confirm: &str,
    l: &Limits,
) -> Result<Bundle> {
    let (result, actual) = build(b, r, source_sha, l)?;
    ensure!(
        confirm == actual.plan_id && reviewed == &actual,
        "EDIT_PLAN_CHANGED"
    );
    Ok(result)
}
