use base64::{Engine, engine::general_purpose::STANDARD};
use schall_smem_exchange::{
    codecs, lexical,
    registry::{Json, Registry},
    *,
};
use std::collections::BTreeMap;
fn rich() -> Bundle {
    let mut b = codecs::read_markdown(
        "# e\u{301}\r\n<script>alert(1)</script>\n````\n[link](file:///private/data)".as_bytes(),
        &Limits::default(),
    )
    .unwrap();
    let id = b.objects[0].id.clone();
    let rev = b.objects[0].current.clone();
    b.objects[0].fields.insert(
        "numbers".into(),
        Value::Array(vec![
            Value::Integer("9007199254740993".into()),
            Value::Integer("-9223372036854775809".into()),
            Value::Decimal("1.2300e+400".into()),
            Value::Float64("8000000000000000".into()),
            Value::Null,
            Value::Text("".into()),
            Value::Object(BTreeMap::new()),
        ]),
    );
    let mut previous = b.objects[0].revisions[0].clone();
    previous.id = "earlier".into();
    previous.text = Some("original ``` fence".into());
    b.objects[0].revisions.insert(0, previous);
    let bytes = b"\0\xff\xfe\r\n";
    let digest = sha256(bytes);
    b.attachments.push(Attachment {
        sha256: digest.clone(),
        media_type: "application/octet-stream".into(),
        bytes: bytes.len() as u64,
        data: Some(STANDARD.encode(bytes)),
        external: Some("../../never-read".into()),
        omitted: false,
    });
    b.objects[0].attachments.push(digest);
    b.relations.push(Relation {
        id: Identity {
            namespace: id.namespace.clone(),
            scope: id.scope.clone(),
            id: "rel".into(),
        },
        from: id.clone(),
        to: id.clone(),
        predicate: "related".into(),
        data: Value::Bool(false),
        evidence: vec![Evidence {
            source: id.clone(),
            revision: Some("earlier".into()),
            locator: "#fragment".into(),
            unresolved: false,
        }],
        unresolved: false,
    });
    b.embeddings.push(Embedding {
        subject: id,
        revision: rev,
        segment: "one".into(),
        model: "synthetic".into(),
        model_digest: "public fixture digest".into(),
        preprocessing: "exact bytes".into(),
        dimension: 2,
        encoding: "f32le".into(),
        base64: STANDARD.encode([0.5f32.to_le_bytes(), (-0.0f32).to_le_bytes()].concat()),
    });
    b.extensions.push(Extension {
        namespace: "unknown.example/1".into(),
        required: false,
        raw: Raw::new("application/octet-stream", b"future extension\0"),
    });
    b
}
fn bad(b: &Bundle) {
    assert!(validate(b, &Limits::default()).is_err());
}
#[test]
fn semantic_json_markdown_roundtrip_retains_every_field() {
    let b = rich();
    let l = Limits::default();
    let json = codecs::write_json(&b, &l).unwrap();
    let decoded = codecs::read_json(json.as_slice(), &l).unwrap();
    assert_eq!(b, decoded);
    let md = codecs::write_markdown(&b, &l).unwrap();
    assert_eq!(b, codecs::read_markdown(md.as_slice(), &l).unwrap());
    assert_eq!(json, codecs::write_json(&decoded, &l).unwrap());
    if let Ok(dir) = std::env::var("SMEM_EXCHANGE_OUTPUT") {
        std::fs::write(std::path::Path::new(&dir).join("rich.json"), json).unwrap();
        std::fs::write(std::path::Path::new(&dir).join("rich.md"), md).unwrap();
    }
}
#[test]
fn json_document_preserves_exact_numbers_bytes_and_unicode() {
    let raw=b"{\"large\":9007199254740993,\"decimal\":1.2300e+400,\"negzero\":-0,\"text\":\"e\\u0301\",\"array\":[null,{},[]]}\r\n";
    let b = codecs::read_json_document(raw.as_slice(), &Limits::default()).unwrap();
    assert_eq!(
        b.objects[0].revisions[0].original.as_ref().unwrap(),
        &Raw::new("application/json", raw)
    );
    let Value::Object(m) = b.objects[0].revisions[0].data.as_ref().unwrap() else {
        panic!()
    };
    assert_eq!(m["large"], Value::Integer("9007199254740993".into()));
    assert_eq!(m["decimal"], Value::Decimal("1.2300e+400".into()));
    assert_eq!(m["text"], Value::Text("e\u{301}".into()));
}
#[test]
fn duplicate_keys_escaped_aliases_invalid_numbers_and_trailing_data_refused() {
    for s in [
        r#"{"a":1,"\u0061":2}"#,
        r#"{"x":{"a":0,"a":1}}"#,
        "01",
        "1.",
        "+1",
        "NaN",
        "true false",
        "[1,]",
        "{\"x\":1,}",
        "\"\\ud800\"",
    ] {
        assert!(
            lexical::parse(s.as_bytes(), &Limits::default()).is_err(),
            "{s}"
        );
    }
    let b = rich();
    let s = String::from_utf8(codecs::write_json(&b, &Limits::default()).unwrap()).unwrap();
    let doubled = s.replacen("\"version\": 1", "\"version\":1,\"version\":1", 1);
    assert!(codecs::read_json(doubled.as_bytes(), &Limits::default()).is_err());
}
#[test]
fn versions_required_capabilities_extensions_and_deletions_fail_closed() {
    let mut b = rich();
    b.version = 2;
    bad(&b);
    b = rich();
    b.required.push("unknown/99".into());
    bad(&b);
    b = rich();
    b.required.clear();
    bad(&b);
    b = rich();
    b.extensions[0].required = true;
    bad(&b);
    b = rich();
    b.scopes[0].deletion_semantics = true;
    bad(&b);
    b = rich();
    b.extensions.push(b.extensions[0].clone());
    bad(&b);
}
#[test]
fn identity_scope_current_history_and_provenance_checks() {
    let mut b = rich();
    b.objects.push(b.objects[0].clone());
    bad(&b);
    b = rich();
    b.objects[0].id.scope = "foreign".into();
    bad(&b);
    b = rich();
    b.objects[0].current = "missing".into();
    bad(&b);
    b = rich();
    b.relations[0].evidence[0].revision = Some("missing".into());
    bad(&b);
    b = rich();
    b.relations[0].to.id = "missing".into();
    bad(&b);
    b.relations[0].unresolved = true;
    validate(&b, &Limits::default()).unwrap();
}
#[test]
fn binary_originals_assets_and_embedding_integrity() {
    let mut b = rich();
    b.objects[0].revisions[0].original.as_mut().unwrap().sha256 = "0".repeat(64);
    bad(&b);
    b = rich();
    b.attachments[0].bytes += 1;
    bad(&b);
    b = rich();
    b.attachments[0].data = Some("AA==\n".into());
    bad(&b);
    b = rich();
    b.embeddings[0].dimension = 3;
    bad(&b);
    b = rich();
    b.embeddings[0].base64 = STANDARD.encode([f32::NAN.to_le_bytes(), 0f32.to_le_bytes()].concat());
    bad(&b);
    b = rich();
    b.embeddings.push(b.embeddings[0].clone());
    bad(&b);
}
#[test]
fn semantic_numbers_never_silently_coerce() {
    for v in [
        Value::Integer("1.0".into()),
        Value::Integer("01".into()),
        Value::Decimal("1e".into()),
        Value::Float64("7ff0000000000000".into()),
        Value::Float64("800000000000000A".into()),
    ] {
        let mut b = rich();
        b.objects[0].fields.insert("bad".into(), v);
        bad(&b);
    }
}
#[test]
fn markdown_view_and_carrier_tampering_refused() {
    let l = Limits::default();
    let md = codecs::write_markdown(&rich(), &l).unwrap();
    let changed = String::from_utf8(md.clone())
        .unwrap()
        .replacen("# S-Mem", "# edited", 1);
    assert!(codecs::read_markdown(changed.as_bytes(), &l).is_err());
    let mut truncated = md.clone();
    truncated.pop();
    assert!(codecs::read_markdown(truncated.as_slice(), &l).is_err());
    let text = String::from_utf8(md).unwrap();
    let (view, tail) = text.rsplit_once("\n<!-- smem.markdown/1\n").unwrap();
    let modified = view.replace("e\u{301}", "changed");
    let mut lines: Vec<_> = tail.split('\n').collect();
    let hash = sha256(modified.as_bytes());
    lines[0] = &hash;
    let forged = format!("{modified}\n<!-- smem.markdown/1\n{}", lines.join("\n"));
    assert!(codecs::read_markdown(forged.as_bytes(), &l).is_err());
}
#[test]
fn plain_markdown_keeps_bytes_links_frontmatter_and_scripts_inert() {
    let raw=b"---\npath: ../../never-read\n---\n# Title\r\n![asset](https://example.invalid/x)\n<script>run()</script>\0";
    let l = Limits::default();
    let a = codecs::read_markdown(raw.as_slice(), &l).unwrap();
    assert_eq!(a.objects[0].current, sha256(raw));
    assert_eq!(
        a.objects[0].revisions[0].text.as_ref().unwrap().as_bytes(),
        raw
    );
    assert!(a.attachments.is_empty());
    assert!(codecs::read_markdown(b"<!-- smem.markdown/2\n".as_slice(), &l).is_err());
    assert!(codecs::read_markdown(b"\xff".as_slice(), &l).is_err());
}
#[test]
fn limits_cancellation_depth_deadline_and_no_partial_result() {
    let b = rich();
    let l = Limits {
        input_bytes: 8,
        ..Limits::default()
    };
    assert!(codecs::read_json_document(b"[12345678]".as_slice(), &l).is_err());
    let l = Limits {
        decoded_bytes: 8,
        ..Limits::default()
    };
    assert!(validate(&b, &l).is_err());
    let l = Limits {
        objects: 0,
        ..Limits::default()
    };
    assert!(validate(&b, &l).is_err());
    let l = Limits {
        nodes: 1,
        ..Limits::default()
    };
    assert!(validate(&b, &l).is_err());
    let l = Limits {
        depth: 1,
        ..Limits::default()
    };
    assert!(lexical::parse(b"[[[0]]]", &l).is_err());
    let l = Limits {
        duration: std::time::Duration::ZERO,
        ..Limits::default()
    };
    assert!(validate(&b, &l).is_err());
    let l = Limits::default();
    l.cancel();
    assert!(codecs::write_json(&b, &l).is_err());
}
#[test]
fn registry_accepts_third_party_adapters_and_rejects_duplicate_ids() {
    let mut r = Registry::default();
    assert_eq!(r.descriptors().len(), 5);
    assert!(r.register(Box::new(Json)).is_err());
    assert!(r.get("unknown").is_none());
    assert!(
        r.get("json-document")
            .unwrap()
            .write(&rich(), &Limits::default())
            .is_err()
    );
    assert!(
        r.get("json")
            .unwrap()
            .read(&mut b"{}".as_slice(), &Limits::default())
            .is_err()
    );
}

#[test]
fn many_revisions_and_cross_references_use_the_exact_revision_index() {
    let mut b = rich();
    let mut rev = b.objects[0].revisions[0].clone();
    rev.original = None;
    rev.text = None;
    for i in 0..2000 {
        rev.id = format!("history-{i}");
        b.objects[0].revisions.push(rev.clone());
    }
    let source = b.objects[0].id.clone();
    b.objects[0].revisions[0].provenance = (0..2000)
        .map(|i| Evidence {
            source: source.clone(),
            revision: Some(format!("history-{i}")),
            locator: String::new(),
            unresolved: false,
        })
        .collect();
    validate(&b, &Limits::default()).unwrap();
    b.objects[0].revisions[0].provenance[1999].revision = Some("missing".into());
    bad(&b);
}
