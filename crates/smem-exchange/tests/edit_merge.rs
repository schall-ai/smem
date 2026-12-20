use schall_smem_exchange::{codecs, edit, merge, *};
fn base() -> Bundle {
    codecs::read_json_document(
        br#"{"decimal":1.2300e+400,"unicode":"e\u0301"}"#.as_slice(),
        &Limits::default(),
    )
    .unwrap()
}
fn request(b: &Bundle, title: &str) -> edit::Request {
    edit::Request {
        version: 1,
        edits: vec![edit::ObjectEdit {
            id: b.objects[0].id.clone(),
            expected_current: b.objects[0].current.clone(),
            title: Some(title.into()),
            fields: vec![],
            text: None,
            data: None,
            note: "public edit".into(),
        }],
    }
}
fn edited(b: &Bundle, title: &str) -> Bundle {
    let r = request(b, title);
    let l = Limits::default();
    let p = edit::plan(b, &r, &sha256(b"source"), &l).unwrap();
    edit::apply(b, &r, &sha256(b"source"), &p, &p.plan_id, &l).unwrap()
}
fn hashes() -> Vec<String> {
    vec![sha256(b"base"), sha256(b"local"), sha256(b"incoming")]
}
fn mr() -> merge::Request {
    merge::Request {
        version: 1,
        choices: vec![],
    }
}
fn merged(b: &Bundle, l: &Bundle, i: &Bundle, r: &merge::Request) -> Bundle {
    let lim = Limits::default();
    let p = merge::plan(b, l, i, r, &hashes(), &lim).unwrap();
    merge::apply(b, l, i, r, &hashes(), &p, &p.plan_id, &lim).unwrap()
}
#[test]
fn edit_appends_revision_preserves_exact_originals_and_numbers() {
    let b = base();
    let out = edited(&b, "NFD e\u{301}");
    assert_eq!(&out.objects[0].revisions[..1], &b.objects[0].revisions);
    assert_eq!(
        out.objects[0].revisions[1].data,
        b.objects[0].revisions[0].data
    );
    assert!(out.objects[0].revisions[1].original.is_none());
    assert_eq!(out.objects[0].id, b.objects[0].id);
    assert_eq!(b, base());
}
#[test]
fn edit_null_and_removal_are_distinct() {
    let b = base();
    let mut r = request(&b, &b.objects[0].title);
    r.edits[0].fields.push(edit::FieldEdit {
        key: "a".into(),
        expected: None,
        value: Some(Value::Null),
    });
    let l = Limits::default();
    let p = edit::plan(&b, &r, &hashes()[0], &l).unwrap();
    let b = edit::apply(&b, &r, &hashes()[0], &p, &p.plan_id, &l).unwrap();
    assert_eq!(b.objects[0].fields["a"], Value::Null);
    let mut r = request(&b, &b.objects[0].title);
    r.edits[0].fields.push(edit::FieldEdit {
        key: "a".into(),
        expected: Some(Value::Null),
        value: None,
    });
    let p = edit::plan(&b, &r, &hashes()[0], &l).unwrap();
    assert!(
        !edit::apply(&b, &r, &hashes()[0], &p, &p.plan_id, &l)
            .unwrap()
            .objects[0]
            .fields
            .contains_key("a")
    );
}
#[test]
fn edit_noop_does_not_invent_history() {
    let b = base();
    assert_eq!(edited(&b, &b.objects[0].title), b);
}
#[test]
fn edit_stale_duplicate_and_tampered_plans_refused() {
    let b = base();
    let mut r = request(&b, "new");
    let l = Limits::default();
    let mut p = edit::plan(&b, &r, &hashes()[0], &l).unwrap();
    assert!(edit::apply(&b, &r, &hashes()[1], &p, &p.plan_id, &l).is_err());
    p.changes.clear();
    assert!(edit::apply(&b, &r, &hashes()[0], &p, &p.plan_id, &l).is_err());
    r.edits[0].expected_current = "stale".into();
    assert!(edit::plan(&b, &r, &hashes()[0], &l).is_err());
    r = request(&b, "new");
    r.edits.push(r.edits[0].clone());
    assert!(edit::plan(&b, &r, &hashes()[0], &l).is_err());
}
#[test]
fn edit_protected_native_and_cancelled_refused() {
    let mut b = base();
    b.objects[0]
        .fields
        .insert("native.record/1".into(), Value::Null);
    assert!(edit::plan(&b, &request(&b, "new"), &hashes()[0], &Limits::default()).is_err());
    let b = base();
    let l = Limits::default();
    l.cancel();
    assert!(edit::plan(&b, &request(&b, "new"), &hashes()[0], &l).is_err());
}
#[test]
fn merge_independent_fields_and_history_without_loss() {
    let b = base();
    let left = edited(&b, "left");
    let mut right = b.clone();
    right.objects[0]
        .fields
        .insert("exact".into(), Value::Decimal("1.2300e+400".into()));
    let out = merged(&b, &left, &right, &mr());
    assert_eq!(out.objects[0].title, "left");
    assert_eq!(out.objects[0].fields, right.objects[0].fields);
    assert_eq!(out.objects[0].revisions, left.objects[0].revisions);
    assert!(!out.scopes[0].complete);
}
#[test]
fn merge_unresolved_blocks_and_explicit_incoming_selects() {
    let b = base();
    let left = edited(&b, "left");
    let right = edited(&b, "right");
    let l = Limits::default();
    let mut r = mr();
    let p = merge::plan(&b, &left, &right, &r, &hashes(), &l).unwrap();
    assert_eq!(p.conflicts.len(), 2);
    assert!(p.result_sha256.is_none());
    assert!(merge::apply(&b, &left, &right, &r, &hashes(), &p, &p.plan_id, &l).is_err());
    for component in ["title", "current"] {
        r.choices.push(merge::Choice {
            id: b.objects[0].id.clone(),
            component: component.into(),
            decision: merge::Decision::Incoming,
        });
    }
    let out = merged(&b, &left, &right, &r);
    assert_eq!(out.objects[0].current, right.objects[0].current);
    assert_eq!(out.objects[0].revisions.len(), 3);
}
#[test]
fn merge_both_forks_identity_graph_evidence_and_vectors() {
    use base64::Engine;
    let mut b = base();
    let id = b.objects[0].id.clone();
    b.relations.push(Relation {
        id: Identity {
            id: "rel".into(),
            ..id.clone()
        },
        from: id.clone(),
        to: id.clone(),
        predicate: "relates".into(),
        data: Value::Null,
        evidence: vec![Evidence {
            source: id.clone(),
            revision: Some(b.objects[0].current.clone()),
            locator: "#public".into(),
            unresolved: false,
        }],
        unresolved: false,
    });
    b.embeddings.push(Embedding {
        subject: id.clone(),
        revision: b.objects[0].current.clone(),
        segment: "s".into(),
        model: "synthetic".into(),
        model_digest: "hash".into(),
        preprocessing: "raw".into(),
        dimension: 1,
        encoding: "f32le".into(),
        base64: base64::engine::general_purpose::STANDARD.encode(0.5f32.to_le_bytes()),
    });
    let left = edited(&b, "left");
    let right = edited(&b, "right");
    let r = merge::Request {
        version: 1,
        choices: vec![merge::Choice {
            id,
            component: "object".into(),
            decision: merge::Decision::Both,
        }],
    };
    let out = merged(&b, &left, &right, &r);
    assert_eq!(out.objects.len(), 2);
    let fork = &out.objects[1];
    assert_eq!(fork.title, "right");
    assert_ne!(fork.id, left.objects[0].id);
    assert!(out.embeddings.iter().any(|e| e.subject == fork.id));
    assert!(
        out.relations
            .iter()
            .any(|e| e.from == fork.id && e.to == fork.id)
    );
    assert!(
        fork.revisions
            .iter()
            .flat_map(|r| &r.provenance)
            .all(|e| e.source == fork.id)
    );
    validate(&out, &Limits::default()).unwrap();
}
#[test]
fn merge_omission_never_deletes() {
    let b = base();
    let mut missing = b.clone();
    missing.objects.clear();
    let out = merged(&b, &missing, &b, &mr());
    assert_eq!(out.objects, b.objects);
}
#[test]
fn merge_rewrites_and_ambiguous_revision_collisions_refused() {
    let b = base();
    let mut left = b.clone();
    left.objects[0].revisions[0].text = Some("rewrite".into());
    assert!(merge::plan(&b, &left, &b, &mr(), &hashes(), &Limits::default()).is_err());
    let mut right = edited(&b, "right");
    let left = edited(&b, "left");
    right.objects[0].revisions[1].id = left.objects[0].current.clone();
    right.objects[0].current = left.objects[0].current.clone();
    assert!(merge::plan(&b, &left, &right, &mr(), &hashes(), &Limits::default()).is_err());
}
#[test]
fn merge_unused_choices_and_source_substitution_refused() {
    let b = base();
    let mut r = mr();
    r.choices.push(merge::Choice {
        id: b.objects[0].id.clone(),
        component: "title".into(),
        decision: merge::Decision::Keep,
    });
    assert!(merge::plan(&b, &b, &b, &r, &hashes(), &Limits::default()).is_err());
    let r = mr();
    let p = merge::plan(&b, &b, &b, &r, &hashes(), &Limits::default()).unwrap();
    let mut h = hashes();
    h[2] = sha256(b"substitute");
    assert!(merge::apply(&b, &b, &b, &r, &h, &p, &p.plan_id, &Limits::default()).is_err());
}
#[test]
fn merge_inert_extension_collision_fails_closed() {
    let mut b = base();
    b.extensions.push(Extension {
        namespace: "public/1".into(),
        required: false,
        raw: Raw::new("application/octet-stream", b"one"),
    });
    let mut i = b.clone();
    i.extensions[0].raw = Raw::new("application/octet-stream", b"two");
    assert!(merge::plan(&b, &b, &i, &mr(), &hashes(), &Limits::default()).is_err());
}
