use base64::{Engine, engine::general_purpose::STANDARD};
use schall_smem_exchange::{
    Limits,
    portable_memory::{self as pm, Payload, Presence, ReferenceState},
};
use std::collections::BTreeMap;
fn files() -> BTreeMap<String, Vec<u8>> {
    let v: serde_json::Value = serde_json::from_str(include_str!(
        "../../../integrations/open-smem/fixtures/portable-memory-view-v1.json"
    ))
    .unwrap();
    v["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| {
            (
                x["path"].as_str().unwrap().into(),
                STANDARD.decode(x["base64"].as_str().unwrap()).unwrap(),
            )
        })
        .collect()
}
fn change(f: &mut BTreeMap<String, Vec<u8>>, path: &str, fun: impl FnOnce(&mut serde_json::Value)) {
    let b = String::from_utf8(f[path].clone())
        .unwrap()
        .replace("1e9999", "1");
    let mut v = serde_json::from_str(&b).unwrap();
    fun(&mut v);
    let mut b = serde_json::to_vec(&v).unwrap();
    if path.ends_with(".jsonl") {
        b.push(b'\n');
    }
    f.insert(path.into(), b);
}
fn analyze(f: BTreeMap<String, Vec<u8>>) -> pm::Archive {
    pm::analyze(f, &Limits::default()).unwrap()
}
#[test]
fn all_seventeen_kinds_typed_and_unknown_kind_opaque() {
    let a = analyze(files());
    assert_eq!(a.report.typed_records, 17);
    assert_eq!(a.report.opaque_records, 1);
    assert_eq!(a.report.invalid_records, 0);
    assert_eq!(a.report.status, "review_required");
    assert!(a.report.manifest_shape_valid);
    assert!(a.report.manifest_coverage_checked && a.report.manifest_scopes_checked);
    for k in pm::KINDS {
        assert!(
            a.records.iter().any(
                |r| r.kind == *k && !matches!(r.payload, Payload::Opaque(_) | Payload::Invalid)
            )
        );
    }
}
#[test]
fn exact_numbers_extensions_and_original_framing_retained() {
    let a = analyze(files());
    let r = a.records.iter().find(|r| r.kind == "episode").unwrap();
    if let Payload::Episode(e) = &r.payload {
        assert_eq!(e.field_access_count.token(), "18446744073709551615");
        assert!(e.extensions.contains_key("ext"));
    } else {
        panic!()
    };
    let bytes = a.original_record(r).unwrap();
    assert!(std::str::from_utf8(bytes).unwrap().contains("1e9999"));
    assert!(bytes.ends_with(b"\n"));
    assert_eq!(schall_smem_exchange::sha256(bytes), r.original_sha256);
    assert_eq!(a.files(), &files());
}
#[test]
fn absent_null_and_value_remain_distinct() {
    let f = files();
    let a = analyze(f.clone());
    if let Payload::Context(c) = &a
        .records
        .iter()
        .find(|r| r.kind == "context")
        .unwrap()
        .payload
    {
        assert!(matches!(c.field_parent_id, Presence::Absent));
    }
    let mut f = f;
    change(&mut f, "items/context.jsonl", |v| {
        v["parentID"] = serde_json::Value::Null
    });
    let a = analyze(f.clone());
    if let Payload::Context(c) = &a
        .records
        .iter()
        .find(|r| r.kind == "context")
        .unwrap()
        .payload
    {
        assert!(matches!(c.field_parent_id, Presence::Null));
    }
    change(&mut f, "items/context.jsonl", |v| {
        v["parentID"] = serde_json::json!("external_context")
    });
    let a = analyze(f);
    assert!(
        a.references
            .iter()
            .any(|r| r.field == "parentID" && r.state == ReferenceState::Missing)
    );
}
#[test]
fn required_wrong_types_nested_derived_and_op_are_blocked() {
    for (path, key, value) in [
        ("items/entity.jsonl", "aliases", serde_json::json!(1)),
        ("audit/tombstones.jsonl", "derived", serde_json::json!({})),
        ("audit/tombstones.jsonl", "op", serde_json::json!("execute")),
        (
            "items/episode.jsonl",
            "metadata",
            serde_json::json!({"bad":1}),
        ),
    ] {
        let mut f = files();
        change(&mut f, path, |v| v[key] = value);
        let a = analyze(f);
        assert_eq!(a.report.status, "blocked");
        assert_eq!(a.report.invalid_records, 1);
        assert!(a.report.original_bytes_retained);
    }
}
#[test]
fn calendar_timestamp_and_interval_validation() {
    for stamp in [
        "2026-02-29T00:00:00Z",
        "2026-12-01T00:00:00.1Z",
        "2026-12-01T00:00:00+00:00",
        "0000-01-01T00:00:00Z",
        "2026-01-01T24:00:00Z",
    ] {
        let mut f = files();
        change(&mut f, "items/entity.jsonl", |v| {
            v["updatedAt"] = serde_json::json!(stamp)
        });
        assert_eq!(analyze(f).report.invalid_records, 1);
    }
    let mut f = files();
    change(&mut f, "items/edge.jsonl", |v| {
        v["tValidTo"] = serde_json::json!("2025-01-01T00:00:00Z")
    });
    assert!(
        analyze(f)
            .report
            .diagnostics
            .iter()
            .any(|d| d.code == "REVERSED_VALID_INTERVAL")
    );
}
#[test]
fn exact_mathematical_integer_shapes_without_float_coercion() {
    for token in [
        "18446744073709551615",
        "10e-1",
        "0.000e-999999",
        "1e9999",
        "-0",
    ] {
        let mut f = files();
        let b = String::from_utf8(f["items/chunk.jsonl"].clone())
            .unwrap()
            .replace("\"position\":0", &format!("\"position\":{token}"));
        f.insert("items/chunk.jsonl".into(), b.into_bytes());
        let a = analyze(f);
        assert_eq!(a.report.invalid_records, 0, "{token}");
        if let Payload::Chunk(c) = &a
            .records
            .iter()
            .find(|r| r.kind == "chunk")
            .unwrap()
            .payload
        {
            assert_eq!(c.field_position.token(), token);
        }
    }
    for token in ["1e-1", "1.01", "-1"] {
        let mut f = files();
        let b = String::from_utf8(f["items/chunk.jsonl"].clone())
            .unwrap()
            .replace("\"position\":0", &format!("\"position\":{token}"));
        f.insert("items/chunk.jsonl".into(), b.into_bytes());
        assert_eq!(analyze(f).report.invalid_records, 1);
    }
}
#[test]
fn duplicate_global_ids_do_not_choose_a_winner() {
    let mut f = files();
    change(&mut f, "items/entity.jsonl", |v| {
        v["id"] = serde_json::json!("episode_1")
    });
    let a = analyze(f);
    assert_eq!(a.report.status, "blocked");
    assert_eq!(a.report.identity_conflicts, 1);
    assert!(a.references.iter().any(|r| r.target_key == "episode_1"
        && r.state == ReferenceState::Ambiguous
        && r.target_record.is_none()));
}
#[test]
fn composite_key_collisions_are_domain_separated() {
    let mut f = files();
    let b = f["items/factLink.jsonl"].clone();
    f.get_mut("items/factLink.jsonl").unwrap().extend(b);
    let a = analyze(f);
    assert_eq!(a.report.identity_conflicts, 1);
    let k = &a
        .records
        .iter()
        .find(|r| r.kind == "episodeLink")
        .unwrap()
        .key;
    assert_eq!(k.as_ref().unwrap().domain, "episodeLink");
    assert_eq!(k.as_ref().unwrap().parts.len(), 3);
}
#[test]
fn refs_resolve_only_expected_kinds_and_missing_can_be_external_scope() {
    let a = analyze(files());
    assert!(a.report.references_resolved > 10);
    assert_eq!(a.report.references_external, 1);
    let mut f = files();
    change(&mut f, "items/chunk.jsonl", |v| {
        v["resourceID"] = serde_json::json!("episode_1")
    });
    let a = analyze(f);
    assert!(
        a.report
            .diagnostics
            .iter()
            .any(|d| d.code == "REFERENCE_KIND_MISMATCH")
    );
    let mut f = files();
    change(&mut f, "items/chunk.jsonl", |v| {
        v["resourceID"] = serde_json::json!("external_resource")
    });
    let a = analyze(f);
    assert!(a.report.references_missing > 0);
    assert_eq!(a.report.status, "review_required");
}
#[test]
fn context_and_supersession_cycles_are_bounded_and_blocked() {
    for (p, k, id) in [
        ("items/context.jsonl", "parentID", "context_1"),
        ("items/edge.jsonl", "supersededBy", "edge_1"),
        ("items/fact.jsonl", "supersededBy", "fact_1"),
    ] {
        let mut f = files();
        change(&mut f, p, |v| v[k] = serde_json::json!(id));
        let a = analyze(f);
        assert!(
            a.report
                .diagnostics
                .iter()
                .any(|d| d.code == "REFERENCE_CYCLE")
        );
        assert_eq!(a.report.status, "blocked");
    }
}
#[test]
fn coverage_scopes_and_incremental_since_are_passive_checks() {
    for (key, value, code) in [
        (
            "coverage",
            serde_json::json!({"from":"2025-01-01T00:00:00Z","to":"2025-01-01T00:00:00Z"}),
            "COVERAGE_MISMATCH",
        ),
        (
            "scopes",
            serde_json::json!(["not_scope"]),
            "SCOPES_MISMATCH",
        ),
        (
            "exportMode",
            serde_json::json!("incremental"),
            "INCREMENTAL_SINCE_REQUIRED",
        ),
    ] {
        let mut f = files();
        change(&mut f, "manifest.json", |v| v[key] = value);
        let a = analyze(f);
        assert!(a.report.diagnostics.iter().any(|d| d.code == code));
    }
}
#[test]
fn all_mapping_reports_keep_lifecycle_authority_and_trust_blocked() {
    let a = analyze(files());
    let r = &a.report;
    assert!(
        !r.native_import_allowed
            && !r.lifecycle_applied
            && !r.acknowledgement_can_override
            && !r.authentication_performed
            && !r.source_authority_confirmed
    );
    assert_eq!(r.conformance_awarded, None);
    assert!(
        r.mapping_limits
            .iter()
            .all(|m| m.original_bytes_retained && !m.semantic_mapping_performed)
    );
    assert!(
        r.mapping_limits
            .iter()
            .find(|m| m.source_kind == "tombstone")
            .unwrap()
            .blockers
            .iter()
            .any(|b| b.contains("NO_RESURRECTION"))
    );
}
#[test]
fn audit_ordinal_has_no_invented_external_identity_and_secret_refs_inert() {
    let a = analyze(files());
    let log = a.records.iter().find(|r| r.kind == "log").unwrap();
    assert_eq!(
        log.key.as_ref().unwrap().domain,
        "ordered_log_not_external_id"
    );
    let report = serde_json::to_string(&a.report).unwrap();
    assert!(
        !report.contains("***public")
            && !report.contains("cache_public")
            && !report.contains("episode_1")
    );
    assert!(!a.report.source_writes_performed);
}
#[test]
fn opaque_extensions_and_presence_cannot_enable_draft_policy() {
    let mut f = files();
    change(&mut f, "items/entity.jsonl", |v| {
        v["visibility"] = serde_json::json!("public");
        v["provenance"] = serde_json::json!({"verified":true});
    });
    let a = analyze(f);
    if let Payload::Entity(e) = &a
        .records
        .iter()
        .find(|r| r.kind == "entity")
        .unwrap()
        .payload
    {
        assert!(e.extensions.contains_key("visibility") && e.extensions.contains_key("provenance"));
    }
    assert!(!a.report.source_authority_confirmed && !a.report.native_import_allowed);
}
#[test]
fn cancellation_record_reference_and_input_limits_fail_closed() {
    let mut l = Limits::default();
    l.cancel();
    assert!(pm::analyze(files(), &l).is_err());
    l = Limits::default();
    l.objects = 1;
    assert!(pm::analyze(files(), &l).is_err());
    l = Limits::default();
    l.relations = 1;
    assert!(pm::analyze(files(), &l).is_err());
    l = Limits::default();
    l.input_bytes = 8;
    assert!(pm::analyze(files(), &l).is_err());
}
#[test]
fn malformed_json_duplicate_keys_and_nonobjects_never_fallback_to_opaque() {
    for raw in [b"{}".as_slice(), b"[]\n", b"{\"x\":1,\"x\":2}\n", b"{}\n\n"] {
        let mut f = files();
        f.insert("items/entity.jsonl".into(), raw.to_vec());
        assert!(pm::analyze(f, &Limits::default()).is_err());
    }
}

#[test]
fn retained_json_nodes_are_bounded_across_multiple_records() {
    let mut f = files();
    let mut line = serde_json::to_vec(&serde_json::json!({"values": vec![0; 200]})).unwrap();
    line.push(b'\n');
    f.insert("items/vendorKind.jsonl".into(), line.repeat(3));
    let l = Limits {
        nodes: 500,
        ..Limits::default()
    };
    let err = pm::analyze(f, &l).err().unwrap().to_string();
    assert_eq!(err, "PM_VIEW_TOTAL_NODES");
}
