use schall_smem_exchange::{
    probe::{self, Input, Status, Strength, Support},
    *,
};
fn probe(raw: &[u8]) -> probe::Report {
    probe::inspect(
        Input {
            prefix: raw,
            total_bytes: raw.len() as u64,
            extension: None,
            media_type: None,
        },
        &Limits::default(),
    )
    .unwrap()
}
fn formats(r: &probe::Report) -> Vec<&str> {
    r.candidates
        .iter()
        .filter(|c| c.strength != Strength::Hint)
        .map(|c| c.format.as_str())
        .collect()
}
#[test]
fn own_profiles_identified_without_validation_or_selection() {
    for (raw, format) in [
        (
            br#"{"format":"smem.exchange/1","version":1,"objects":[]}"#.as_slice(),
            "json",
        ),
        (
            br#"{"record":"header","data":{"format":"smem.jsonl/1","version":1}}"#,
            "jsonl",
        ),
        (br#"{"format":"smem.directory/1","version":1}"#, "directory"),
        (
            br#"{"format":"smem.markdown-directory/1","version":1}"#,
            "markdown-directory",
        ),
        (
            b"# S-Mem semantic Markdown\n\nProfile: smem.markdown/1.\n",
            "markdown",
        ),
    ] {
        let r = probe(raw);
        assert_eq!(r.status, Status::Recognized);
        assert_eq!(formats(&r), [format]);
        assert!(!r.auto_import && !r.full_validation_performed && !r.authentication_performed);
        assert_eq!(r.selected_format, None);
    }
}
#[test]
fn generic_single_line_json_is_ambiguous_but_pretty_json_and_json_lines_differ() {
    let r = probe(b"{\"a\":1}\n");
    assert_eq!(r.status, Status::Ambiguous);
    assert_eq!(formats(&r), ["json-document", "jsonl-document"]);
    assert_eq!(formats(&probe(b"{\n\"a\":1\n}\n")), ["json-document"]);
    assert_eq!(formats(&probe(b"0\n1\nnull\n")), ["jsonl-document"]);
}
#[test]
fn future_claims_and_bad_owned_syntax_have_no_generic_fallback() {
    for raw in [
        br#"{"format":"smem.exchange/9","version":9}"#.as_slice(),
        br#"{"format":"smem.future/1","version":1}"#,
        br#"{"format":"smem.exchange/1","version":9007199254740993}"#,
        br#"{"format":"smem.exchange/1","version":1.0}"#,
        b"SMEMV2\0\0",
        b"<!-- smem.markdown/99\n",
    ] {
        let r = probe(raw);
        assert_eq!(r.status, Status::Unsupported, "{raw:?}");
        assert!(
            r.candidates
                .iter()
                .all(|c| !c.format.ends_with("-document"))
        );
    }
    let r = probe(br#"{"format":"smem.exchange/1","version":1,"x":0,"x":1}"#);
    assert_eq!(r.status, Status::Blocked);
}
#[test]
fn nested_strings_are_not_root_profile_claims() {
    let r =
        probe(br#"{"text":"smem.exchange/1","nested":{"format":"smem.exchange/1","version":1}}"#);
    assert_eq!(r.status, Status::Ambiguous);
    assert!(!formats(&r).contains(&"json"));
    let r = probe(br#"{"text":"<!-- smem.markdown/2"}"#);
    assert_eq!(r.status, Status::Ambiguous);
    let r = probe(b"{\"text\":\"<!-- smem.markdown/2\"}\n{\"x\":1}\n");
    assert_eq!(formats(&r), ["jsonl-document"]);
}
#[test]
fn extension_and_mime_hints_never_override_content_or_select_unknown_text() {
    let raw = br#"{"format":"smem.exchange/1","version":1}"#;
    let r = probe::inspect(
        Input {
            prefix: raw,
            total_bytes: raw.len() as u64,
            extension: Some("SMEM"),
            media_type: Some("application/json"),
        },
        &Limits::default(),
    )
    .unwrap();
    assert_eq!(r.status, Status::Recognized);
    assert!(r.hint_conflict);
    assert_eq!(
        r.candidates
            .iter()
            .find(|c| c.format == "native")
            .unwrap()
            .strength,
        Strength::Hint
    );
    let r = probe::inspect(
        Input {
            prefix: b"ordinary text",
            total_bytes: 13,
            extension: Some("md"),
            media_type: None,
        },
        &Limits::default(),
    )
    .unwrap();
    assert_eq!(r.status, Status::Unknown);
    assert_eq!(r.candidates[0].support, Support::Unconfirmed);
}
#[test]
fn bounded_prefix_preserves_partial_claim_and_does_not_read_suffix() {
    let raw = b"{\"format\":\"smem.exchange/1\",\"version\":1,\"objects\":[";
    let r = probe::inspect(
        Input {
            prefix: raw,
            total_bytes: 1_000_000,
            extension: None,
            media_type: None,
        },
        &Limits::default(),
    )
    .unwrap();
    assert!(r.truncated);
    assert_eq!(r.status, Status::Recognized);
    assert_eq!(r.sample_sha256, sha256(raw));
    assert_eq!(formats(&r), ["json"]);
    let mut raw = b"# heading\n".to_vec();
    raw.push(0xc3);
    let r = probe::inspect(
        Input {
            prefix: &raw,
            total_bytes: 100,
            extension: None,
            media_type: None,
        },
        &Limits::default(),
    )
    .unwrap();
    assert_eq!(formats(&r), ["markdown"]);
}
#[test]
fn sample_hint_node_depth_cancel_and_deadline_limits_are_enforced() {
    let raw = vec![b' '; probe::MAX_SAMPLE + 1];
    assert!(
        probe::inspect(
            Input {
                prefix: &raw,
                total_bytes: raw.len() as u64,
                extension: None,
                media_type: None
            },
            &Limits::default()
        )
        .is_err()
    );
    assert!(
        probe::inspect(
            Input {
                prefix: b"x",
                total_bytes: 0,
                extension: None,
                media_type: None
            },
            &Limits::default()
        )
        .is_err()
    );
    let hint = "x".repeat(129);
    assert!(
        probe::inspect(
            Input {
                prefix: b"",
                total_bytes: 0,
                extension: None,
                media_type: Some(&hint)
            },
            &Limits::default()
        )
        .is_err()
    );
    let l = Limits {
        nodes: 1,
        ..Limits::default()
    };
    let r = probe::inspect(
        Input {
            prefix: br#"{"format":"smem.exchange/1","version":1}"#,
            total_bytes: 40,
            extension: None,
            media_type: None,
        },
        &l,
    )
    .unwrap();
    assert_eq!(r.status, Status::Incomplete);
    let l = Limits::default();
    l.cancel();
    assert!(
        probe::inspect(
            Input {
                prefix: b"0",
                total_bytes: 1,
                extension: None,
                media_type: None
            },
            &l
        )
        .is_err()
    );
    let l = Limits {
        duration: std::time::Duration::ZERO,
        ..Limits::default()
    };
    assert!(
        probe::inspect(
            Input {
                prefix: b"0",
                total_bytes: 1,
                extension: None,
                media_type: None
            },
            &l
        )
        .is_err()
    );
}
#[test]
fn line_sampling_is_capped_and_binary_and_bom_are_not_text_guesses() {
    let raw = "0\n".repeat(33);
    let r = probe(raw.as_bytes());
    assert!(r.notices.iter().any(|n| n == "JSON_LINE_PROBE_LIMIT_32"));
    assert_eq!(formats(&r), ["jsonl-document"]);
    assert_eq!(probe(b"\xff\0text").status, Status::Unknown);
    assert_eq!(probe(b"\xef\xbb\xbf{}\n").status, Status::Blocked);
}
#[test]
fn registry_probe_never_invokes_custom_adapters() {
    use schall_smem_exchange::registry::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    struct Bomb;
    impl Adapter for Bomb {
        fn descriptor(&self) -> Descriptor {
            CALLS.fetch_add(1, Ordering::Relaxed);
            Descriptor {
                id: "external",
                ..Json.descriptor()
            }
        }
        fn read(&self, _: &mut dyn std::io::Read, _: &Limits) -> anyhow::Result<Bundle> {
            panic!("must not run")
        }
        fn write(&self, _: &Bundle, _: &Limits) -> anyhow::Result<Vec<u8>> {
            panic!("must not run")
        }
    }
    let mut r = Registry::default();
    r.register(Box::new(Bomb)).unwrap();
    CALLS.store(0, Ordering::Relaxed);
    let p = r
        .probe(
            Input {
                prefix: b"0",
                total_bytes: 1,
                extension: None,
                media_type: None,
            },
            &Limits::default(),
        )
        .unwrap();
    assert_eq!(p.status, Status::Ambiguous);
    assert_eq!(CALLS.load(Ordering::Relaxed), 0);
}

#[test]
fn complete_late_profile_keys_override_generic_views_and_incomplete_budget_is_honest() {
    let mut raw = String::from("{");
    for i in 0..40 {
        raw.push_str(&format!("\"field{i}\":0,"));
    }
    raw.push_str("\"format\":\"smem.exchange/9\",\"version\":9}");
    let r = probe(raw.as_bytes());
    assert_eq!(r.status, Status::Unsupported);
    assert_eq!(formats(&r), ["json"]);
    let raw = br#"{"record":"header","data":{"format":"smem.jsonl/1","version":1,"scopes":[]}}"#;
    let l = Limits {
        nodes: 1,
        ..Limits::default()
    };
    let r = probe::inspect(
        Input {
            prefix: raw,
            total_bytes: raw.len() as u64,
            extension: None,
            media_type: None,
        },
        &l,
    )
    .unwrap();
    assert_eq!(r.status, Status::Incomplete);
}
