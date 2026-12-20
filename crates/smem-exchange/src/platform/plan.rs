use super::*;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    SemanticCarrier,
    TextView,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum History {
    Selected,
    Ancestors,
    AllRetained,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub format: String,
    pub version: u32,
    pub target: Target,
    pub select: Vec<RevisionRef>,
    pub history: History,
    pub representations: Vec<String>,
}
pub struct BoundRequest {
    request: Request,
    sha256: String,
}
impl BoundRequest {
    pub fn request(&self) -> &Request {
        &self.request
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    ReviewRequired,
    Blocked,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Resolution {
    Included,
    OutsideSelection,
    External,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Current,
    Historical,
    Stale,
    Unresolved,
    NotMaterialized,
    Unsupported,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlannedRevision {
    pub reference_sha256: String,
    pub explicitly_selected: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlannedDependency {
    pub id_sha256: String,
    pub required: bool,
    pub resolution: Resolution,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlannedRepresentation {
    pub id_sha256: String,
    pub kind: RepresentationKind,
    pub state: State,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingCode {
    RequiredDependencyOutsideSelection,
    OptionalDependencyOutsideSelection,
    RequiredDependencyExternal,
    OptionalDependencyExternal,
    RepresentationOwnerOutsideSelection,
    RepresentationSourceOutsideSelection,
    RepresentationSourceExternal,
    RepresentationParentOutsideSelection,
    RepresentationStale,
    RepresentationHistorical,
    RepresentationNotMaterialized,
    RepresentationUnsupported,
    RepresentationUnresolved,
    TextMissing,
    UnresolvedCoreReference,
    InertExtensions,
    SourceClaimsUnverified,
    LifecycleUnsupported,
    TargetNotExecuted,
    PortableMemorySemanticMappingIncomplete,
    PrivacyAndSecretSafetyUnverified,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub code: FindingCode,
    pub subject_sha256: String,
    pub blocking: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LossKind {
    UnselectedObjects,
    UnselectedRevisions,
    UnselectedRepresentations,
    UnselectedDependencies,
    OriginalBytes,
    StructuredData,
    ObjectFields,
    Provenance,
    Timestamps,
    Attachments,
    Graph,
    Vectors,
    OpaqueExtensions,
    ProfileSemantics,
    RevisionIdentity,
    UnmappedSourceRecords,
    PortableMemorySemantics,
    PortableMemoryArchiveFiles,
    UnselectedGraph,
    UnselectedVectors,
    UnselectedAttachments,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Loss {
    pub component: LossKind,
    pub count: usize,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Safety {
    pub native_import: bool,
    pub native_mapping: bool,
    pub writes: bool,
    pub projection_executed: bool,
    pub platform_execution: bool,
    pub model_calls: bool,
    pub lifecycle_applied: bool,
    pub authentication: bool,
    pub source_authority: bool,
    pub loss_ack_override: bool,
    pub privacy_closure_verified: bool,
    pub secret_safety_verified: bool,
    pub conformance_awarded: Option<String>,
}
impl Safety {
    fn inert() -> Self {
        Self {
            native_import: false,
            native_mapping: false,
            writes: false,
            projection_executed: false,
            platform_execution: false,
            model_calls: false,
            lifecycle_applied: false,
            authentication: false,
            source_authority: false,
            loss_ack_override: false,
            privacy_closure_verified: false,
            secret_safety_verified: false,
            conformance_awarded: None,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub format: String,
    pub version: u32,
    pub mapping_version: String,
    pub origin: Origin,
    pub source_model_sha256: String,
    pub request_sha256: String,
    pub target: Target,
    pub history: History,
    pub revisions: Vec<PlannedRevision>,
    pub dependencies: Vec<PlannedDependency>,
    pub representations: Vec<PlannedRepresentation>,
    pub losses: Vec<Loss>,
    pub findings: Vec<Finding>,
    pub status: Status,
    pub safety: Safety,
    pub plan_id: String,
}
fn fingerprint<T: Serialize>(v: &T) -> Result<String> {
    Ok(sha256(&serde_json::to_vec(v)?))
}
fn finding(
    out: &mut Vec<Finding>,
    code: FindingCode,
    subject_sha256: String,
    blocking: bool,
) -> Result<()> {
    ensure!(out.len() < 4096, "PLATFORM_FINDING_LIMIT_NARROW_SELECTION");
    out.push(Finding {
        code,
        subject_sha256,
        blocking,
    });
    Ok(())
}
fn loss(out: &mut Vec<Loss>, component: LossKind, count: usize) {
    if count > 0 {
        out.push(Loss { component, count });
    }
}
pub fn read_request(raw: &[u8], limits: &Limits) -> Result<BoundRequest> {
    let l = budget(limits);
    let start = Instant::now();
    l.check(start)?;
    let r: Request = parse(raw, &l)?;
    ensure!(
        r.format == "smem.platform-projection-request/0" && r.version == 0,
        "PLATFORM_REQUEST_VERSION"
    );
    ensure!(
        !r.select.is_empty() && r.select.len() <= l.objects && r.representations.len() <= l.objects,
        "PLATFORM_SELECTION_LIMIT"
    );
    let mut seen = BTreeSet::new();
    for v in &r.select {
        l.check(start)?;
        identity(&v.object)?;
        id(&v.revision)?;
        ensure!(!v.external && seen.insert(v), "PLATFORM_SELECTION");
    }
    let mut seen = BTreeSet::new();
    for v in &r.representations {
        l.check(start)?;
        id(v)?;
        ensure!(seen.insert(v), "PLATFORM_DUPLICATE_SELECTION");
    }
    l.check(start)?;
    Ok(BoundRequest {
        request: r,
        sha256: sha256(raw),
    })
}
/// A deterministic preview only. No dependency is silently added; history is
/// expanded only by the explicit history policy. Hashes confer no authority.
pub fn plan(snapshot: &Snapshot, bound: &BoundRequest, limits: &Limits) -> Result<Plan> {
    let l = budget(limits);
    let start = Instant::now();
    l.check(start)?;
    let s = &snapshot.model;
    validate_source(s, &remaining(&l, start)?)?;
    let index = Index::new(s);
    let req = &bound.request;
    ensure!(
        req.select.len() <= l.objects && req.representations.len() <= l.objects,
        "PLATFORM_SELECTION_LIMIT"
    );
    let mut selected: BTreeSet<RevisionRef> = req.select.iter().cloned().collect();
    for v in &selected {
        index.reference(v, false)?;
    }
    match req.history {
        History::Selected => {}
        History::AllRetained => {
            let objects: BTreeSet<_> = selected.iter().map(|r| r.object.clone()).collect();
            for i in objects {
                for r in &index.objects[&i].revisions {
                    l.check(start)?;
                    selected.insert(RevisionRef {
                        object: i.clone(),
                        revision: r.id.clone(),
                        external: false,
                    });
                    ensure!(selected.len() <= l.objects, "PLATFORM_SELECTION_LIMIT");
                }
            }
        }
        History::Ancestors => {
            let parents: BTreeMap<_, _> = s
                .profile
                .records
                .iter()
                .flat_map(|r| {
                    r.ancestry
                        .iter()
                        .map(move |p| ((&r.object, p.revision.as_str()), &p.parents))
                })
                .collect();
            let mut queue: VecDeque<_> = selected.iter().cloned().collect();
            while let Some(v) = queue.pop_front() {
                l.check(start)?;
                for p in parents[&(&v.object, v.revision.as_str())] {
                    let r = RevisionRef {
                        object: v.object.clone(),
                        revision: p.clone(),
                        external: false,
                    };
                    if selected.insert(r.clone()) {
                        ensure!(selected.len() <= l.objects, "PLATFORM_SELECTION_LIMIT");
                        queue.push_back(r);
                    }
                }
            }
        }
    }
    let explicit: BTreeSet<_> = req.select.iter().collect();
    let revisions = selected
        .iter()
        .map(|r| {
            Ok(PlannedRevision {
                reference_sha256: fingerprint(r)?,
                explicitly_selected: explicit.contains(r),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let subject = fingerprint(&snapshot.origin)?;
    let mut findings = Vec::new();
    let mut dependencies = Vec::new();
    for d in &s.profile.dependencies {
        l.check(start)?;
        if !selected.contains(&d.from) {
            continue;
        }
        let resolution = if d.to.external {
            Resolution::External
        } else if selected.contains(&d.to) {
            Resolution::Included
        } else {
            Resolution::OutsideSelection
        };
        let hash = fingerprint(&d.id)?;
        let code = match (&resolution, d.required) {
            (Resolution::Included, _) => None,
            (Resolution::External, true) => Some(FindingCode::RequiredDependencyExternal),
            (Resolution::External, false) => Some(FindingCode::OptionalDependencyExternal),
            (Resolution::OutsideSelection, true) => {
                Some(FindingCode::RequiredDependencyOutsideSelection)
            }
            (Resolution::OutsideSelection, false) => {
                Some(FindingCode::OptionalDependencyOutsideSelection)
            }
        };
        if let Some(c) = code {
            finding(&mut findings, c, hash.clone(), d.required)?;
        }
        dependencies.push(PlannedDependency {
            id_sha256: hash,
            required: d.required,
            resolution,
        });
    }
    let reps = &s.profile.representations;
    let by_id: BTreeMap<_, _> = reps
        .iter()
        .enumerate()
        .map(|(i, r)| (r.id.as_str(), i))
        .collect();
    let edges = reps.iter().enumerate().flat_map(|(i, r)| {
        let by_id = &by_id;
        r.depends_on.iter().map(move |d| (by_id[d.as_str()], i))
    });
    let order = topological(reps.len(), edges, &l, start)?;
    let attachments: BTreeMap<_, _> = s
        .bundle
        .attachments
        .iter()
        .map(|a| (a.sha256.as_str(), a.data.is_some()))
        .collect();
    let graph_state: BTreeMap<_, _> = s
        .bundle
        .relations
        .iter()
        .map(|r| {
            (
                &r.id,
                r.unresolved || r.evidence.iter().any(|e| e.unresolved),
            )
        })
        .collect();
    let mut states = vec![State::Current; reps.len()];
    for i in order {
        l.check(start)?;
        let r = &reps[i];
        let mut state = if index.objects[&r.owner.object].current == r.owner.revision {
            State::Current
        } else {
            State::Historical
        };
        for v in &r.sources {
            let next = if v.external {
                State::Unresolved
            } else if index.objects[&v.object].current != v.revision {
                if matches!(
                    r.kind,
                    RepresentationKind::Original | RepresentationKind::History
                ) {
                    State::Historical
                } else {
                    State::Stale
                }
            } else {
                State::Current
            };
            state = state.max(next);
        }
        for parent in &r.depends_on {
            let mut p = states[by_id[parent.as_str()]].clone();
            if p == State::Historical
                && !matches!(
                    r.kind,
                    RepresentationKind::Original | RepresentationKind::History
                )
            {
                p = State::Stale;
            }
            state = state.max(p);
        }
        match &r.output {
            Output::TrainingDataset { sha256 } if !attachments[sha256.as_str()] => {
                state = state.max(State::NotMaterialized)
            }
            Output::Graph { relations } if relations.iter().any(|id| graph_state[id]) => {
                state = state.max(State::Unresolved)
            }
            Output::Unavailable {
                reason: Unavailable::NotMaterialized,
            } => state = state.max(State::NotMaterialized),
            Output::Unavailable {
                reason: Unavailable::Unsupported,
            } => state = state.max(State::Unsupported),
            _ => {}
        }
        states[i] = state;
    }
    let chosen: BTreeSet<_> = req.representations.iter().map(String::as_str).collect();
    let mut representations = Vec::new();
    for name in &req.representations {
        l.check(start)?;
        let i = *by_id
            .get(name.as_str())
            .context("PLATFORM_REPRESENTATION_SELECTION")?;
        let r = &reps[i];
        let hash = fingerprint(name)?;
        if !selected.contains(&r.owner) {
            finding(
                &mut findings,
                FindingCode::RepresentationOwnerOutsideSelection,
                hash.clone(),
                true,
            )?;
        }
        for v in &r.sources {
            if v.external {
                finding(
                    &mut findings,
                    FindingCode::RepresentationSourceExternal,
                    hash.clone(),
                    true,
                )?;
            } else if !selected.contains(v) {
                finding(
                    &mut findings,
                    FindingCode::RepresentationSourceOutsideSelection,
                    hash.clone(),
                    true,
                )?;
            }
        }
        for p in &r.depends_on {
            if !chosen.contains(p.as_str()) {
                finding(
                    &mut findings,
                    FindingCode::RepresentationParentOutsideSelection,
                    hash.clone(),
                    true,
                )?;
            }
        }
        let code = match states[i] {
            State::Stale => Some(FindingCode::RepresentationStale),
            State::Historical => Some(FindingCode::RepresentationHistorical),
            State::Unresolved => Some(FindingCode::RepresentationUnresolved),
            State::NotMaterialized => Some(FindingCode::RepresentationNotMaterialized),
            State::Unsupported => Some(FindingCode::RepresentationUnsupported),
            State::Current => None,
        };
        if let Some(c) = code {
            finding(
                &mut findings,
                c,
                hash.clone(),
                matches!(
                    states[i],
                    State::Unresolved | State::NotMaterialized | State::Unsupported
                ),
            )?;
        }
        representations.push(PlannedRepresentation {
            id_sha256: hash,
            kind: r.kind.clone(),
            state: states[i].clone(),
        });
    }
    let objects: BTreeSet<_> = selected.iter().map(|r| &r.object).collect();
    let mut losses = Vec::new();
    loss(
        &mut losses,
        LossKind::UnselectedObjects,
        s.bundle.objects.len() - objects.len(),
    );
    loss(
        &mut losses,
        LossKind::UnselectedRevisions,
        index.revisions.len() - selected.len(),
    );
    loss(
        &mut losses,
        LossKind::UnselectedRepresentations,
        reps.len() - req.representations.len(),
    );
    loss(
        &mut losses,
        LossKind::UnselectedDependencies,
        s.profile.dependencies.len() - dependencies.len(),
    );
    if let Origin::PortableMemorySnapshot {
        source_records,
        mapped_records,
        source_files,
        ..
    } = &snapshot.origin
    {
        loss(
            &mut losses,
            LossKind::UnmappedSourceRecords,
            source_records - mapped_records,
        );
        loss(
            &mut losses,
            LossKind::PortableMemorySemantics,
            *source_records,
        );
        loss(
            &mut losses,
            LossKind::PortableMemoryArchiveFiles,
            *source_files,
        );
        finding(
            &mut findings,
            FindingCode::PortableMemorySemanticMappingIncomplete,
            subject.clone(),
            false,
        )?;
    }
    let mut original = 0;
    let mut data = 0;
    let mut provenance = 0;
    let mut times = 0;
    for v in &selected {
        l.check(start)?;
        let rev = index.revisions[&(&v.object, v.revision.as_str())];
        original += usize::from(rev.original.is_some());
        data += usize::from(rev.data.is_some());
        times += rev.times.len();
        provenance += rev.provenance.len();
        for e in &rev.provenance {
            if e.unresolved
                || !objects.contains(&e.source)
                || e.revision.as_ref().is_some_and(|rev| {
                    !selected.contains(&RevisionRef {
                        object: e.source.clone(),
                        revision: rev.clone(),
                        external: false,
                    })
                })
            {
                finding(
                    &mut findings,
                    FindingCode::UnresolvedCoreReference,
                    fingerprint(v)?,
                    false,
                )?;
            }
        }
    }
    let graph = s
        .bundle
        .relations
        .iter()
        .filter(|r| objects.contains(&r.from) || objects.contains(&r.to))
        .collect::<Vec<_>>();
    for r in &graph {
        l.check(start)?;
        if r.unresolved
            || !objects.contains(&r.from)
            || !objects.contains(&r.to)
            || r.evidence.iter().any(|e| {
                e.unresolved
                    || !objects.contains(&e.source)
                    || e.revision.as_ref().is_some_and(|rev| {
                        !selected.contains(&RevisionRef {
                            object: e.source.clone(),
                            revision: rev.clone(),
                            external: false,
                        })
                    })
            })
        {
            finding(
                &mut findings,
                FindingCode::UnresolvedCoreReference,
                fingerprint(&r.id)?,
                false,
            )?;
        }
    }
    let mut assets: BTreeSet<_> = objects
        .iter()
        .flat_map(|i| index.objects[*i].attachments.iter())
        .collect();
    for name in &req.representations {
        if let Output::TrainingDataset { sha256 } = &reps[by_id[name.as_str()]].output {
            assets.insert(sha256);
        }
    }
    let vector_count = s
        .bundle
        .embeddings
        .iter()
        .filter(|e| {
            selected.contains(&RevisionRef {
                object: e.subject.clone(),
                revision: e.revision.clone(),
                external: false,
            })
        })
        .count();
    loss(
        &mut losses,
        LossKind::UnselectedGraph,
        s.bundle.relations.len() - graph.len(),
    );
    loss(
        &mut losses,
        LossKind::UnselectedVectors,
        s.bundle.embeddings.len() - vector_count,
    );
    loss(
        &mut losses,
        LossKind::UnselectedAttachments,
        s.bundle.attachments.len() - assets.len(),
    );
    if req.target == Target::TextView {
        for v in &selected {
            if index.revisions[&(&v.object, v.revision.as_str())]
                .text
                .is_none()
            {
                finding(
                    &mut findings,
                    FindingCode::TextMissing,
                    fingerprint(v)?,
                    true,
                )?;
            }
        }
        loss(&mut losses, LossKind::OriginalBytes, original);
        loss(&mut losses, LossKind::StructuredData, data);
        loss(
            &mut losses,
            LossKind::ObjectFields,
            objects.iter().map(|i| index.objects[*i].fields.len()).sum(),
        );
        loss(&mut losses, LossKind::Provenance, provenance);
        loss(&mut losses, LossKind::Timestamps, times);
        loss(&mut losses, LossKind::Attachments, assets.len());
        loss(&mut losses, LossKind::Graph, graph.len());
        loss(&mut losses, LossKind::Vectors, vector_count);
        loss(
            &mut losses,
            LossKind::OpaqueExtensions,
            s.bundle.extensions.len(),
        );
        loss(&mut losses, LossKind::ProfileSemantics, 1);
        loss(&mut losses, LossKind::RevisionIdentity, selected.len());
    }
    if !s.bundle.extensions.is_empty() {
        finding(
            &mut findings,
            FindingCode::InertExtensions,
            subject.clone(),
            false,
        )?;
    }
    for code in [
        FindingCode::SourceClaimsUnverified,
        FindingCode::LifecycleUnsupported,
        FindingCode::PrivacyAndSecretSafetyUnverified,
        FindingCode::TargetNotExecuted,
    ] {
        finding(&mut findings, code, subject.clone(), false)?;
    }
    let mut p = Plan {
        format: "smem.platform-projection-plan/0".into(),
        version: 0,
        mapping_version: MAPPING_VERSION.into(),
        origin: snapshot.origin.clone(),
        source_model_sha256: snapshot.model_sha256.clone(),
        request_sha256: bound.sha256.clone(),
        target: req.target.clone(),
        history: req.history.clone(),
        revisions,
        dependencies,
        representations,
        losses,
        findings,
        status: Status::ReviewRequired,
        safety: Safety::inert(),
        plan_id: String::new(),
    };
    if p.findings.iter().any(|f| f.blocking) {
        p.status = Status::Blocked;
    }
    p.plan_id = fingerprint(&p)?;
    ensure!(
        serde_json::to_vec(&p)?.len() <= l.input_bytes,
        "PLATFORM_PLAN_LIMIT"
    );
    l.check(start)?;
    Ok(p)
}
pub fn read_plan(raw: &[u8], l: &Limits) -> Result<Plan> {
    let p: Plan = parse(raw, &budget(l))?;
    ensure!(
        p.format == "smem.platform-projection-plan/0"
            && p.version == 0
            && p.mapping_version == MAPPING_VERSION,
        "PLATFORM_PLAN_VERSION"
    );
    ensure!(p.safety == Safety::inert(), "PLATFORM_PLAN_SAFETY");
    digest(&p.plan_id)?;
    digest(&p.source_model_sha256)?;
    digest(&p.request_sha256)?;
    Ok(p)
}
pub fn verify_plan(
    snapshot: &Snapshot,
    request: &BoundRequest,
    expected: &Plan,
    l: &Limits,
) -> Result<()> {
    ensure!(
        plan(snapshot, request, l)? == *expected,
        "PLATFORM_PLAN_BINDING"
    );
    Ok(())
}
