use schall_smem_exchange::{self as ex, Limits, platform as p};
fn source() -> p::Source {
    serde_json::from_str(include_str!(
        "../../../integrations/open-smem/fixtures/platform-memory-v0/source.json"
    ))
    .unwrap()
}
fn request() -> p::Request {
    serde_json::from_str(include_str!(
        "../../../integrations/open-smem/fixtures/platform-memory-v0/request.json"
    ))
    .unwrap()
}
fn snapshot(s: &p::Source) -> anyhow::Result<p::Snapshot> {
    p::read_source(
        &serde_json::to_vec(s)?,
        p::InputFormat::SourceJson,
        &Limits::default(),
    )
}
fn plan(s: &p::Source, r: &p::Request) -> p::Plan {
    p::plan(
        &snapshot(s).unwrap(),
        &p::read_request(&serde_json::to_vec(r).unwrap(), &Limits::default()).unwrap(),
        &Limits::default(),
    )
    .unwrap()
}
#[test]
fn all_types_and_six_representation_kinds_are_typed() {
    let s = source();
    let v = snapshot(&s).unwrap();
    assert_eq!(v.source(), &s);
    assert_eq!(s.profile.records.len(), 12);
    assert_eq!(plan(&s, &request()).representations.len(), 18);
}
#[test]
fn carrier_roundtrips_all_existing_text_carriers() {
    let l = Limits::default();
    let v = snapshot(&source()).unwrap();
    let b = v.carrier(&l).unwrap();
    for carrier in [
        ex::codecs::write_json(&b, &l).unwrap(),
        ex::codecs::write_markdown(&b, &l).unwrap(),
        ex::jsonl::write(&b, &l).unwrap(),
    ]
    .iter()
    .enumerate()
    {
        let read = match carrier.0 {
            0 => ex::codecs::read_json(carrier.1.as_slice(), &l),
            1 => ex::codecs::read_markdown(carrier.1.as_slice(), &l),
            _ => ex::jsonl::read(carrier.1.as_slice(), &l),
        }
        .unwrap();
        assert_eq!(b, read);
    }
    let raw = ex::codecs::write_json(&b, &l).unwrap();
    let v2 = p::read_source(&raw, p::InputFormat::ExchangeJson, &l).unwrap();
    assert_eq!(v.source(), v2.source());
    assert_eq!(b, v2.carrier(&l).unwrap());
}
#[test]
fn exact_values_null_presence_unknown_bytes_retained() {
    let s = source();
    let b = snapshot(&s).unwrap().carrier(&Limits::default()).unwrap();
    assert_eq!(
        b.objects[0].fields["exact_number"],
        ex::Value::Integer("9007199254740993".into())
    );
    assert!(!b.objects[0].fields.contains_key("absent"));
    assert_eq!(b.objects[0].fields["present_null"], ex::Value::Null);
    assert_eq!(b.extensions[0], s.bundle.extensions[0]);
    assert_eq!(b.objects, s.bundle.objects);
}
#[test]
fn source_and_request_byte_bindings_are_exact() {
    let s = source();
    let l = Limits::default();
    let bytes = serde_json::to_vec(&s).unwrap();
    let v = p::read_source(&bytes, p::InputFormat::SourceJson, &l).unwrap();
    let rb = serde_json::to_vec(&request()).unwrap();
    let r = p::read_request(&rb, &l).unwrap();
    let a = p::plan(&v, &r, &l).unwrap();
    p::verify_plan(&v, &r, &a, &l).unwrap();
    let mut other = bytes.clone();
    other.push(b' ');
    let v2 = p::read_source(&other, p::InputFormat::SourceJson, &l).unwrap();
    assert!(p::verify_plan(&v2, &r, &a, &l).is_err());
    let mut rb2 = rb;
    rb2.push(b'\n');
    let r2 = p::read_request(&rb2, &l).unwrap();
    assert!(p::verify_plan(&v, &r2, &a, &l).is_err());
}
#[test]
fn forged_plan_and_safety_flags_are_rejected() {
    let l = Limits::default();
    let v = snapshot(&source()).unwrap();
    let r = p::read_request(&serde_json::to_vec(&request()).unwrap(), &l).unwrap();
    let mut a = p::plan(&v, &r, &l).unwrap();
    a.safety.native_import = true;
    assert!(p::verify_plan(&v, &r, &a, &l).is_err());
    a = p::plan(&v, &r, &l).unwrap();
    a.findings.clear();
    assert!(p::verify_plan(&v, &r, &a, &l).is_err());
}
#[test]
fn required_dependencies_block_without_automatic_selection() {
    let s = source();
    let mut r = request();
    r.select.retain(|v| v.object.id == "layout");
    r.representations.clear();
    let a = plan(&s, &r);
    assert_eq!(a.status, p::Status::Blocked);
    assert_eq!(a.revisions.len(), 1);
    assert!(
        a.findings
            .iter()
            .any(|f| f.code == p::FindingCode::RequiredDependencyOutsideSelection && f.blocking)
    );
}
#[test]
fn optional_and_external_dependencies_remain_explicit() {
    let mut s = source();
    s.profile.dependencies[0].required = false;
    s.profile.dependencies[0].to.external = true;
    s.profile.dependencies[0].to.object.namespace = "external.example".into();
    let a = plan(&s, &request());
    assert_eq!(a.status, p::Status::ReviewRequired);
    assert!(
        a.dependencies
            .iter()
            .any(|d| d.resolution == p::Resolution::External && !d.required)
    );
    s.profile.dependencies[0].required = true;
    assert_eq!(plan(&s, &request()).status, p::Status::Blocked);
}
#[test]
fn history_requires_explicit_policy_and_cannot_rewrite() {
    let s = source();
    let mut r = request();
    r.select.retain(|v| v.object.id == "function_container");
    r.representations.clear();
    r.history = p::History::Selected;
    assert_eq!(plan(&s, &r).revisions.len(), 1);
    r.history = p::History::Ancestors;
    assert_eq!(plan(&s, &r).revisions.len(), 2);
    let a = plan(&s, &r);
    assert_eq!(
        a.revisions.iter().filter(|v| v.explicitly_selected).count(),
        1
    );
    assert_eq!(s, source());
}
#[test]
fn revision_cycles_and_missing_parents_rejected() {
    let mut s = source();
    s.profile.records[4].ancestry[0].parents = vec!["v2".into()];
    assert!(snapshot(&s).is_err());
    s = source();
    s.profile.records[4].ancestry[1].parents = vec!["missing".into()];
    assert!(snapshot(&s).is_err());
}
#[test]
fn exact_identity_scope_and_dependency_types_checked() {
    let mut s = source();
    s.profile.dependencies[0].to.object.scope = "other".into();
    assert!(snapshot(&s).is_err());
    s = source();
    s.profile.dependencies[0].to = s.profile.dependencies[0].from.clone();
    assert!(snapshot(&s).is_err());
}
#[test]
fn representation_cycles_and_dangling_parents_rejected() {
    let mut s = source();
    s.profile.representations[13].depends_on = vec!["record".into()];
    assert!(snapshot(&s).is_err());
    s = source();
    s.profile.representations[13].depends_on = vec!["missing".into()];
    assert!(snapshot(&s).is_err());
}
#[test]
fn stale_vectors_propagate_to_dependent_representations() {
    let mut s = source();
    s.profile.representations[16].depends_on = vec!["vector".into()];
    let a = plan(&s, &request());
    let hash = ex::sha256(&serde_json::to_vec("training").unwrap());
    assert_eq!(
        a.representations
            .iter()
            .find(|r| r.id_sha256 == hash)
            .unwrap()
            .state,
        p::State::Stale
    );
}
#[test]
fn representation_sources_and_parents_do_not_expand_selection() {
    let mut r = request();
    r.history = p::History::Selected;
    let a = plan(&source(), &r);
    assert_eq!(a.status, p::Status::Blocked);
    assert!(
        a.findings
            .iter()
            .any(|f| f.code == p::FindingCode::RepresentationSourceOutsideSelection)
    );
    let mut s = source();
    s.profile.representations[13].depends_on = vec!["function_container-v2-original".into()];
    r = request();
    r.representations = vec!["record".into()];
    assert!(
        plan(&s, &r)
            .findings
            .iter()
            .any(|f| f.code == p::FindingCode::RepresentationParentOutsideSelection)
    );
}
#[test]
fn output_lineage_vector_bindings_and_graph_refs_checked() {
    let mut s = source();
    if let p::Output::Vector { key } = &mut s.profile.representations[15].output {
        key.preprocessing = "other".into();
    }
    assert!(snapshot(&s).is_err());
    s = source();
    s.profile.representations[14].sources.pop();
    assert!(snapshot(&s).is_err());
    s = source();
    s.profile.representations[0].sources = s.profile.representations[1].sources.clone();
    assert!(snapshot(&s).is_err());
}
#[test]
fn unavailable_representations_cannot_appear_current() {
    for reason in [p::Unavailable::NotMaterialized, p::Unavailable::Unsupported] {
        let mut s = source();
        s.profile.representations[15].output = p::Output::Unavailable { reason };
        let a = plan(&s, &request());
        assert_eq!(a.status, p::Status::Blocked);
        assert!(
            a.representations
                .iter()
                .any(|r| matches!(r.state, p::State::NotMaterialized | p::State::Unsupported))
        );
    }
}
#[test]
fn text_preview_reports_original_structural_and_profile_losses() {
    let mut r = request();
    r.target = p::Target::TextView;
    let a = plan(&source(), &r);
    for kind in [
        p::LossKind::OriginalBytes,
        p::LossKind::StructuredData,
        p::LossKind::ObjectFields,
        p::LossKind::Graph,
        p::LossKind::Vectors,
        p::LossKind::Attachments,
        p::LossKind::ProfileSemantics,
        p::LossKind::RevisionIdentity,
    ] {
        assert!(a.losses.iter().any(|l| l.component == kind && l.count > 0));
    }
    let mut s = source();
    s.bundle.objects[0].revisions[0].text = None;
    assert_eq!(plan(&s, &r).status, p::Status::Blocked);
}
#[test]
fn test_claims_require_all_bindings_and_remain_unverified() {
    let mut s = source();
    s.profile.records[10].test_claims[0].code_sha256 = None;
    assert!(snapshot(&s).is_err());
    s.profile.records[10].test_claims[0].status = p::TestStatus::NotRun;
    assert!(snapshot(&s).is_ok());
    let a = plan(&s, &request());
    assert!(
        a.findings
            .iter()
            .any(|f| f.code == p::FindingCode::SourceClaimsUnverified)
    );
    assert!(
        !a.safety.authentication && !a.safety.source_authority && !a.safety.projection_executed
    );
}
#[test]
fn unknown_profile_required_extensions_and_native_source_blocked() {
    let mut s = source();
    s.profile.version = 1;
    assert!(snapshot(&s).is_err());
    s = source();
    s.bundle
        .required
        .push(ex::NATIVE_ROUNDTRIP_CAPABILITY.into());
    assert!(snapshot(&s).is_err());
    let l = Limits::default();
    let mut b = snapshot(&source()).unwrap().carrier(&l).unwrap();
    b.extensions.last_mut().unwrap().required = true;
    assert!(
        p::read_source(
            &serde_json::to_vec(&b).unwrap(),
            p::InputFormat::ExchangeJson,
            &l
        )
        .is_err()
    );
}
#[test]
fn empty_duplicate_unknown_selection_and_duplicate_json_refused() {
    let l = Limits::default();
    let mut r = request();
    r.select.clear();
    assert!(p::read_request(&serde_json::to_vec(&r).unwrap(), &l).is_err());
    r = request();
    r.select.push(r.select[0].clone());
    assert!(p::read_request(&serde_json::to_vec(&r).unwrap(), &l).is_err());
    assert!(p::read_request(b"{\"format\":0,\"format\":0}", &l).is_err());
    r = request();
    r.representations.push("unknown".into());
    let br = p::read_request(&serde_json::to_vec(&r).unwrap(), &l).unwrap();
    assert!(p::plan(&snapshot(&source()).unwrap(), &br, &l).is_err());
}
#[test]
fn cancellation_and_reduced_limits_fail_closed() {
    let l = Limits::default();
    l.cancel();
    assert!(
        p::read_source(
            &serde_json::to_vec(&source()).unwrap(),
            p::InputFormat::SourceJson,
            &l
        )
        .is_err()
    );
    let v = snapshot(&source()).unwrap();
    let br = p::read_request(&serde_json::to_vec(&request()).unwrap(), &Limits::default()).unwrap();
    let l = Limits {
        objects: 1,
        ..Limits::default()
    };
    assert!(p::plan(&v, &br, &l).is_err());
    assert!(
        p::read_source(
            &serde_json::to_vec(&source()).unwrap(),
            p::InputFormat::SourceJson,
            &l
        )
        .is_err()
    );
}
#[test]
fn finding_overflow_requires_narrower_selection() {
    let mut s = source();
    let base = s.profile.dependencies[0].clone();
    s.profile.dependencies = (0..4100)
        .map(|i| {
            let mut d = base.clone();
            d.id = format!("optional-{i}");
            d.required = false;
            d
        })
        .collect();
    let mut r = request();
    r.select.retain(|v| v.object.id == "layout");
    r.history = p::History::Selected;
    r.representations.clear();
    let l = Limits::default();
    let v = snapshot(&s).unwrap();
    let br = p::read_request(&serde_json::to_vec(&r).unwrap(), &l).unwrap();
    assert!(
        p::plan(&v, &br, &l)
            .unwrap_err()
            .to_string()
            .contains("PLATFORM_FINDING_LIMIT_NARROW_SELECTION")
    );
}
#[test]
fn ancestry_supports_branches_and_multiple_parents() {
    let mut s = source();
    let mut rev = s.bundle.objects[4].revisions[1].clone();
    rev.id = "v3".into();
    s.bundle.objects[4].revisions.push(rev);
    s.profile.records[4].ancestry.push(p::Parents {
        revision: "v3".into(),
        parents: vec!["v1".into(), "v2".into()],
    });
    let mut r = request();
    r.select.retain(|v| v.object.id == "function_container");
    r.select[0].revision = "v3".into();
    r.representations.clear();
    r.history = p::History::Ancestors;
    assert_eq!(plan(&s, &r).revisions.len(), 3);
}
#[test]
fn omitted_dataset_bytes_and_unresolved_graph_cannot_appear_current() {
    let mut s = source();
    s.bundle.attachments[0].omitted = true;
    s.bundle.attachments[0].data = None;
    s.bundle.attachments[0].external = Some("https://never-fetch.invalid/public-synthetic".into());
    let a = plan(&s, &request());
    assert_eq!(a.status, p::Status::Blocked);
    assert!(
        a.representations
            .iter()
            .any(|r| r.kind == p::RepresentationKind::TrainingDataset
                && r.state == p::State::NotMaterialized)
    );
    s = source();
    s.bundle.relations[0].unresolved = true;
    let a = plan(&s, &request());
    assert_eq!(a.status, p::Status::Blocked);
    assert!(
        a.representations
            .iter()
            .any(|r| r.kind == p::RepresentationKind::Graph && r.state == p::State::Unresolved)
    );
}
