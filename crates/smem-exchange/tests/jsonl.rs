use base64::{Engine, engine::general_purpose::STANDARD};
use schall_smem_exchange::{codecs, jsonl, *};
fn rich() -> Bundle {
    let mut b = codecs::read_json_document(
        br#"{"large":9007199254740993,"decimal":1.2300e+400,"unicode":"e\u0301"}"#.as_slice(),
        &Limits::default(),
    )
    .unwrap();
    let id = b.objects[0].id.clone();
    let rev = b.objects[0].current.clone();
    let bytes = b"\0\xff\xfe";
    let hash = sha256(bytes);
    b.attachments.push(Attachment {
        sha256: hash.clone(),
        media_type: "application/octet-stream".into(),
        bytes: 3,
        data: Some(STANDARD.encode(bytes)),
        external: Some("https://never.invalid/private".into()),
        omitted: false,
    });
    b.objects[0].attachments.push(hash);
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
            revision: Some(rev.clone()),
            locator: "#public".into(),
            unresolved: false,
        }],
        unresolved: false,
    });
    b.embeddings.push(Embedding {
        subject: id,
        revision: rev,
        segment: "one".into(),
        model: "synthetic".into(),
        model_digest: "public".into(),
        preprocessing: "raw".into(),
        dimension: 1,
        encoding: "f32le".into(),
        base64: STANDARD.encode((-0.0f32).to_le_bytes()),
    });
    b.extensions.push(Extension {
        namespace: "future/1".into(),
        required: false,
        raw: Raw::new("application/octet-stream", b"inert\0"),
    });
    b
}
#[test]
fn semantic_all_records_exact_roundtrip() {
    let b = rich();
    let l = Limits::default();
    let raw = jsonl::write(&b, &l).unwrap();
    assert_eq!(raw.split(|c| *c == b'\n').count(), 8);
    assert_eq!(b, jsonl::read(raw.as_slice(), &l).unwrap());
    assert_eq!(
        raw,
        jsonl::write(&jsonl::read(raw.as_slice(), &l).unwrap(), &l).unwrap()
    );
}
#[test]
fn footer_truncation_mutation_duplicate_and_reorder_refused() {
    let l = Limits::default();
    let raw = jsonl::write(&rich(), &l).unwrap();
    let mut lines: Vec<_> = raw
        .split_inclusive(|c| *c == b'\n')
        .map(|l| l.to_vec())
        .collect();
    let mut bad = lines[..lines.len() - 1].concat();
    assert!(jsonl::read(bad.as_slice(), &l).is_err());
    bad = raw.clone();
    bad.extend_from_slice(lines.last().unwrap());
    assert!(jsonl::read(bad.as_slice(), &l).is_err());
    lines.swap(1, 2);
    assert!(jsonl::read(lines.concat().as_slice(), &l).is_err());
    let text = String::from_utf8(raw).unwrap();
    let bad = text.replacen("\"version\":1", "\"version\":1,\"version\":1", 1);
    assert!(jsonl::read(bad.as_bytes(), &l).is_err());
}
#[test]
fn malformed_framing_and_future_profiles_refused() {
    let l = Limits::default();
    for raw in [
        b"".as_slice(),
        b"\n",
        b"{}\n",
        b"\xef\xbb\xbf{}\n",
        b"{\"record\":\"header\",\"data\":{}}\n",
    ] {
        assert!(jsonl::read(raw, &l).is_err());
    }
    let raw = jsonl::write(&rich(), &l).unwrap();
    assert!(jsonl::read(&raw[..raw.len() - 1], &l).is_err());
    let future = String::from_utf8(raw)
        .unwrap()
        .replace("smem.jsonl/1", "smem.jsonl/2");
    assert!(jsonl::read(future.as_bytes(), &l).is_err());
}
#[test]
fn generic_lines_preserve_exact_bytes_duplicates_numbers_and_crlf() {
    let raw=b"{\"n\":9007199254740993,\"d\":1.2300e+400}\r\n{\"n\":9007199254740993,\"d\":1.2300e+400}\r\nnull";
    let b = jsonl::read_documents(raw.as_slice(), &Limits::default()).unwrap();
    assert_eq!(b.objects.len(), 3);
    assert_ne!(b.objects[0].id, b.objects[1].id);
    assert_eq!(b.objects[0].current, b.objects[1].current);
    let restored: Vec<_> = b
        .objects
        .iter()
        .flat_map(|o| {
            STANDARD
                .decode(&o.revisions[0].original.as_ref().unwrap().base64)
                .unwrap()
        })
        .collect();
    assert_eq!(restored, raw);
    let Value::Object(m) = b.objects[0].revisions[0].data.as_ref().unwrap() else {
        panic!()
    };
    assert_eq!(m["d"], Value::Decimal("1.2300e+400".into()));
}
#[test]
fn generic_blank_duplicate_keys_bad_utf8_and_bad_numbers_refused() {
    for raw in [
        b"".as_slice(),
        b"{}\n\n",
        b"{\"a\":1,\"a\":2}\n",
        b"01\n",
        b"\xff\n",
        b"{} {}\n",
    ] {
        assert!(jsonl::read_documents(raw, &Limits::default()).is_err());
    }
}
#[test]
fn bounded_input_output_cancel_and_object_count() {
    let b = rich();
    let l = Limits {
        input_bytes: 10,
        ..Limits::default()
    };
    assert!(jsonl::write(&b, &l).is_err());
    assert!(jsonl::read_documents(b"{\"long\":123456789}".as_slice(), &l).is_err());
    let l = Limits {
        objects: 1,
        ..Limits::default()
    };
    assert!(jsonl::read_documents(b"0\n0".as_slice(), &l).is_err());
    let l = Limits::default();
    l.cancel();
    assert!(jsonl::write(&b, &l).is_err());
    assert!(jsonl::read(b"{}\n".as_slice(), &l).is_err());
}
