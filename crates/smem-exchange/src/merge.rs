//! Three-way, field-level merge. Missing input never means deletion or permission.
use crate::{codecs, edit, *};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Instant,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Keep,
    Incoming,
    Both,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub id: Identity,
    pub component: String,
    pub decision: Decision,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub version: u32,
    pub choices: Vec<Choice>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Conflict {
    pub id: Identity,
    pub component: String,
    pub base_sha256: String,
    pub local_sha256: String,
    pub incoming_sha256: String,
    pub decision: Option<Decision>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub format: String,
    pub source_sha256: Vec<String>,
    pub model_sha256: Vec<String>,
    pub request_sha256: String,
    pub result_sha256: Option<String>,
    pub conflicts: Vec<Conflict>,
    pub additions: usize,
    pub forks: Vec<(Identity, Identity)>,
    pub plan_id: String,
}
fn index(b: &Bundle) -> BTreeMap<Identity, Object> {
    b.objects
        .iter()
        .map(|o| (o.id.clone(), o.clone()))
        .collect()
}
#[allow(clippy::too_many_arguments)]
fn choose<T: Clone + PartialEq + Serialize>(
    id: &Identity,
    component: &str,
    base: &T,
    local: &T,
    incoming: &T,
    choices: &BTreeMap<(Identity, String), Decision>,
    conflicts: &mut Vec<Conflict>,
    used: &mut BTreeSet<(Identity, String)>,
) -> Result<T> {
    if local == incoming {
        return Ok(local.clone());
    }
    if local == base {
        return Ok(incoming.clone());
    }
    if incoming == base {
        return Ok(local.clone());
    }
    let key = (id.clone(), component.into());
    let decision = choices.get(&key).copied();
    if decision.is_some() {
        used.insert(key);
    }
    conflicts.push(Conflict {
        id: id.clone(),
        component: component.into(),
        base_sha256: edit::digest(base)?,
        local_sha256: edit::digest(local)?,
        incoming_sha256: edit::digest(incoming)?,
        decision,
    });
    ensure!(
        decision != Some(Decision::Both),
        "MERGE_BOTH_REQUIRES_OBJECT_CHOICE"
    );
    Ok(if decision == Some(Decision::Incoming) {
        incoming.clone()
    } else {
        local.clone()
    })
}
fn history(base: &Object, child: &Object) -> Result<()> {
    for old in &base.revisions {
        if let Some(r) = child.revisions.iter().find(|r| r.id == old.id) {
            ensure!(r == old, "MERGE_HISTORY_REWRITE");
        }
    }
    Ok(())
}
fn remap(e: &mut Evidence, forks: &BTreeMap<Identity, Identity>) {
    if let Some(id) = forks.get(&e.source) {
        e.source = id.clone();
    }
}
fn build(
    base: &Bundle,
    local: &Bundle,
    incoming: &Bundle,
    r: &Request,
    sources: &[String],
    l: &Limits,
) -> Result<(Option<Bundle>, Plan)> {
    let start = Instant::now();
    for b in [base, local, incoming] {
        validate(b, l)?;
        edit::ordinary(b)?;
    }
    ensure!(
        r.version == 1
            && r.choices.len() <= l.nodes
            && sources.len() == 3
            && sources.iter().all(|s| crate::validate::digest(s)),
        "MERGE_REQUEST"
    );
    let mut choices = BTreeMap::new();
    for c in &r.choices {
        ensure!(
            choices
                .insert((c.id.clone(), c.component.clone()), c.decision)
                .is_none(),
            "MERGE_DUPLICATE_CHOICE"
        );
    }
    let bi = index(base);
    let li = index(local);
    let ii = index(incoming);
    let ids: BTreeSet<_> = bi
        .keys()
        .chain(li.keys())
        .chain(ii.keys())
        .cloned()
        .collect();
    let mut forks = BTreeMap::new();
    let mut conflicts = Vec::new();
    let mut used = BTreeSet::new();
    let mut result = Bundle::default();
    let mut additions = 0;
    for id in ids {
        l.check(start)?;
        let b = bi.get(&id);
        let local = li.get(&id).or(b);
        let incoming = ii.get(&id).or(b);
        let (Some(left), Some(right)) = (local, incoming) else {
            result
                .objects
                .push(local.or(incoming).context("MERGE_OBJECT")?.clone());
            additions += 1;
            continue;
        };
        if let Some(old) = b {
            history(old, left)?;
            history(old, right)?;
        }
        if choices.get(&(id.clone(), "object".into())) == Some(&Decision::Both) {
            ensure!(left != right, "MERGE_UNUSED_CHOICE");
            used.insert((id.clone(), "object".into()));
            let fork = Identity {
                namespace: format!("smem.merge.alternative/{}", edit::digest(&id)?),
                scope: id.scope.clone(),
                id: edit::digest(&(id.clone(), right))?,
            };
            ensure!(
                !bi.contains_key(&fork) && !li.contains_key(&fork) && !ii.contains_key(&fork),
                "MERGE_FORK_COLLISION"
            );
            let mut other = right.clone();
            other.id = fork.clone();
            forks.insert(id.clone(), fork.clone());
            result.objects.push(left.clone());
            result.objects.push(other);
            continue;
        }
        let Some(old) = b else {
            additions += 1;
            let selected = choose(
                &id,
                "object",
                &None,
                &Some(left.clone()),
                &Some(right.clone()),
                &choices,
                &mut conflicts,
                &mut used,
            )?;
            result.objects.push(selected.unwrap());
            continue;
        };
        ensure!(
            left.kind == old.kind && right.kind == old.kind,
            "MERGE_KIND_CHANGED"
        );
        let mut merged = left.clone();
        merged.title = choose(
            &id,
            "title",
            &old.title,
            &left.title,
            &right.title,
            &choices,
            &mut conflicts,
            &mut used,
        )?;
        merged.current = choose(
            &id,
            "current",
            &old.current,
            &left.current,
            &right.current,
            &choices,
            &mut conflicts,
            &mut used,
        )?;
        merged.attachments = choose(
            &id,
            "attachments",
            &old.attachments,
            &left.attachments,
            &right.attachments,
            &choices,
            &mut conflicts,
            &mut used,
        )?;
        let keys: BTreeSet<_> = old
            .fields
            .keys()
            .chain(left.fields.keys())
            .chain(right.fields.keys())
            .cloned()
            .collect();
        merged.fields.clear();
        for key in keys {
            if let Some(value) = choose(
                &id,
                &format!("field:{key}"),
                &old.fields.get(&key).cloned(),
                &left.fields.get(&key).cloned(),
                &right.fields.get(&key).cloned(),
                &choices,
                &mut conflicts,
                &mut used,
            )? {
                merged.fields.insert(key, value);
            }
        }
        let mut revisions = BTreeMap::new();
        merged.revisions.clear();
        for o in [old, left, right] {
            for v in &o.revisions {
                if let Some(previous) = revisions.insert(v.id.clone(), v.clone()) {
                    ensure!(previous == *v, "MERGE_REVISION_COLLISION");
                } else {
                    merged.revisions.push(v.clone());
                }
            }
        }
        result.objects.push(merged);
    }
    ensure!(used.len() == choices.len(), "MERGE_UNUSED_CHOICE");
    // The incoming fork is a distinct source. Remap its explicit references, never raw originals.
    for o in &mut result.objects {
        if forks.values().any(|id| id == &o.id) {
            for v in &mut o.revisions {
                for e in &mut v.provenance {
                    remap(e, &forks);
                }
            }
        }
    }
    let revisions: BTreeMap<_, BTreeSet<_>> = result
        .objects
        .iter()
        .map(|o| {
            (
                o.id.clone(),
                o.revisions.iter().map(|v| v.id.clone()).collect(),
            )
        })
        .collect();
    for o in &mut result.objects {
        for v in &mut o.revisions {
            for e in &mut v.provenance {
                if let Some(rev) = &e.revision
                    && !e.unresolved
                        && !revisions
                            .get(&e.source)
                            .is_some_and(|ids| ids.contains(rev))
                        && let Some(fork) = forks.get(&e.source)
                        && revisions.get(fork).is_some_and(|ids| ids.contains(rev))
                    {
                        e.source = fork.clone();
                    }
            }
        }
    }
    for b in [base, local, incoming] {
        for s in &b.required {
            if !result.required.contains(s) {
                result.required.push(s.clone());
            }
        }
        for s in &b.scopes {
            if !result
                .scopes
                .iter()
                .any(|v| v.namespace == s.namespace && v.scope == s.scope)
            {
                let mut s = s.clone();
                s.complete = false;
                result.scopes.push(s);
            }
        }
    }
    for id in forks.values() {
        result.scopes.push(Scope {
            namespace: id.namespace.clone(),
            scope: id.scope.clone(),
            complete: false,
            deletion_semantics: false,
        });
    }
    let mut relations = BTreeMap::new();
    for (n, b) in [base, local, incoming].iter().enumerate() {
        for original in &b.relations {
            let mut rel = original.clone();
            if n == 2 {
                let old = rel.clone();
                if let Some(v) = forks.get(&rel.from) {
                    rel.from = v.clone();
                }
                if let Some(v) = forks.get(&rel.to) {
                    rel.to = v.clone();
                }
                for e in &mut rel.evidence {
                    remap(e, &forks);
                }
                if rel != old {
                    rel.id = Identity {
                        namespace: "smem.merge.relation/1".into(),
                        scope: rel.id.scope.clone(),
                        id: edit::digest(&rel)?,
                    };
                }
            }
            if let Some(previous) = relations.insert(rel.id.clone(), rel.clone()) {
                ensure!(previous == rel, "MERGE_RELATION_COLLISION");
            }
        }
    }
    for (original, fork) in &forks {
        let rel = Relation {
            id: Identity {
                namespace: "smem.merge.alternative/1".into(),
                scope: original.scope.clone(),
                id: edit::digest(&(original, fork))?,
            },
            from: fork.clone(),
            to: original.clone(),
            predicate: "smem:alternative_of".into(),
            data: Value::Null,
            evidence: vec![],
            unresolved: false,
        };
        ensure!(
            relations.insert(rel.id.clone(), rel).is_none(),
            "MERGE_RELATION_COLLISION"
        );
    }
    result.relations = relations.into_values().collect();
    let mut assets = BTreeMap::new();
    let mut vectors = BTreeMap::new();
    let mut extensions = BTreeMap::new();
    for (n, b) in [base, local, incoming].iter().enumerate() {
        for a in &b.attachments {
            if let Some(old) = assets.insert(a.sha256.clone(), a.clone()) {
                ensure!(old == *a, "MERGE_ATTACHMENT_COLLISION");
            }
        }
        for original in &b.embeddings {
            let mut e = original.clone();
            if n == 2
                && let Some(id) = forks.get(&e.subject)
            {
                e.subject = id.clone();
            }
            let key = edit::digest(&(
                &e.subject,
                &e.revision,
                &e.segment,
                &e.model,
                &e.model_digest,
                &e.preprocessing,
            ))?;
            if let Some(old) = vectors.insert(key, e.clone()) {
                ensure!(old == e, "MERGE_VECTOR_COLLISION");
            }
        }
        for e in &b.extensions {
            if let Some(old) = extensions.insert(e.namespace.clone(), e.clone()) {
                ensure!(old == *e, "MERGE_EXTENSION_COLLISION");
            }
        }
    }
    result.attachments = assets.into_values().collect();
    result.embeddings = vectors.into_values().collect();
    result.extensions = extensions.into_values().collect();
    validate(&result, l)?;
    let ready = conflicts.iter().all(|c| c.decision.is_some());
    let hash = if ready {
        Some(codecs::model_hash(&result, l)?)
    } else {
        None
    };
    let mut plan = Plan {
        format: "smem.semantic.merge-plan/1".into(),
        source_sha256: sources.to_vec(),
        model_sha256: vec![
            codecs::model_hash(base, l)?,
            codecs::model_hash(local, l)?,
            codecs::model_hash(incoming, l)?,
        ],
        request_sha256: edit::digest(r)?,
        result_sha256: hash,
        conflicts,
        additions,
        forks: forks.into_iter().collect(),
        plan_id: String::new(),
    };
    plan.plan_id = edit::digest(&plan)?;
    l.check(start)?;
    Ok((ready.then_some(result), plan))
}
pub fn plan(
    base: &Bundle,
    local: &Bundle,
    incoming: &Bundle,
    r: &Request,
    sources: &[String],
    l: &Limits,
) -> Result<Plan> {
    Ok(build(base, local, incoming, r, sources, l)?.1)
}
#[allow(clippy::too_many_arguments)]
pub fn apply(
    base: &Bundle,
    local: &Bundle,
    incoming: &Bundle,
    r: &Request,
    sources: &[String],
    reviewed: &Plan,
    confirm: &str,
    l: &Limits,
) -> Result<Bundle> {
    let (result, actual) = build(base, local, incoming, r, sources, l)?;
    ensure!(
        confirm == actual.plan_id && reviewed == &actual,
        "MERGE_PLAN_CHANGED"
    );
    result.context("MERGE_REVIEW_REQUIRED")
}
