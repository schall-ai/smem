# SMEM U01: Platform Memory snapshot and projection planning, candidate v0

4 December 2026. This is an optional experimental profile and a **planning API**.
It is not a native importer, a SchallOS materializer, a lifecycle implementation or
an interoperability badge. Existing `smem.exchange/1`, SMEMV1 and Import78 contracts
are unchanged. The new profile does not require the Memory application to run.
The current converter binary still links the legacy native SDK; removing that
dependency from a separate portable CLI belongs to U02.

## Explicit wire contracts

The strict control schema is `crates/smem-exchange/platform.schema.json`, Draft2020-12,
with `$id urn:smem:platform:0`. It references the unchanged exchange schema
`urn:smem:exchange:1`; validators must load both locally. No URI/schema fetch occurs.
Shape validation does not validate reference integrity, transformation correctness,
source authority, confidentiality, canonical JSON or any foreign conformance level.

`smem.platform-source/0` contains version0, an existing exchange `bundle` and a typed
`profile` (`smem.platform-memory/0`, version0). The bundle has exactly one profile
record per object. Stable identity is the exact `(namespace, scope, id)` tuple,
never a title, digest-generated authority or a currently active platform object.
Revision references bind that identity plus an exact revision and an explicit
`external` flag. Internal unknown references are errors; explicit external sources
remain unresolved and confer no authority.

The twelve profile types map deterministically to existing core kinds:

| Profile types | Core kind |
| --- | --- |
| system_object, layout_object | entity |
| issue, test_result | event |
| data_structure, layout, function_container, dependency, requirement, decision, experiment, historical_context | document |

Every retained object revision has an ancestry entry. Parents are same-object,
known, unique revisions; cycles fail closed. Multiple parents and branches are
allowed. This is retained revision ancestry, not valid-time/system-time semantics,
a complete source history, a migration or a deletion ledger. Object fields describe
the snapshot; historical changes belong in revision data, not inferred old fields.
Platform-specific payloads remain typed generic Value data: U01 does not validate
SSC layout geometry, function code semantics or a host-specific schema. Stricter
platform payload contracts belong to their adapters.
Typed `Value` maps preserve missing keys versus typed Null and exact numeric tokens.
Optional control fields such as `transformation`, text-field selection and test
hashes accept absent/null as the same optional value; no three-way presence claim
is made for those fields. Raw originals remain exact, including line endings.

Dependencies bind exact from/to revisions and a required flag. A layout or layout
object `uses_definition` targets a function_container. `uses_schema` targets a
data_structure; implements_requirement, records_decision and observes_issue target
the corresponding type. A test_result checks_experiment edge targets an experiment.
Other dependency kinds are derives_from and context_member. Dependencies are data,
not installed functions, jobs, permissions or execution requests.

Each test_result revision carries a TestClaim: status, static/simulated/executed
method and SHA256-shaped suite/code/input/evidence bindings. All four hashes are
required unless status is not_run. These are **source claims**: U01 does not open
or execute evidence, verify a test actually ran, equate simulation with real
execution, or award research/BSFZ eligibility.

## Representations and provenance

Original, relational, graph, vector, training_dataset and history representations
have IDs, an exact owner revision, explicit source revisions, optional representation
parents and an output binding. Derived representations require a transformation
ID/version/parameter hash. The representation dependency graph must be acyclic.
Original representations bind their owner's actual Raw original, have that single
source, and have no transformation or representation parents. They cannot be
relabeled derived output.

A relational output binds an existing revision; graph output binds existing edge
identities and declares all endpoint/evidence sources. A vector binds the exact
subject/revision/segment/model/model_digest/preprocessing tuple; model names alone
are insufficient. A training output binds an existing attachment hash. History
binds explicit retained revisions. An output may instead declare not_materialized
or unsupported; those states block a requested projection. A training attachment
without contained bytes is not_materialized; an explicitly unresolved graph edge
or edge evidence makes the graph unresolved. U01 never fetches missing data. No provider, model,
training job, database or external attachment is started or fetched.

States are current, historical, stale, unresolved, not_materialized and unsupported.
Original/history views of older revisions are historical; other derived outputs
using noncurrent sources are stale. A stale representation parent makes its derived
children stale, even if those children claim current sources. External sources
remain unresolved. This checks declared bindings against the retained snapshot,
not whether an external system has since changed or whether a transformation was
truthful. Parameter hashes alone do not prove computation correctness.

## Backward-compatible inert carrier

`Snapshot::carrier(limits)` returns the entire source bundle with an optional
`schall.platform-memory/0` Extension, `required=false`, application/json Raw profile
bytes and SHA256. Unknown optional namespaces remain inert. The existing generic
JSON, Markdown and JSONL carriers preserve those bytes and all base data; no new
required capability is registered. Required unknown capabilities/extensions,
unknown profile versions or known invalid profile structures fail closed.

This first prototype stores a **complete immutable profile snapshot** in one
extension. It deliberately does not implement profile-aware edit/merge. Changing
its bytes under the same namespace collides in the existing opaque merge; adding
or remapping object revisions requires a newly validated source snapshot. It is
not the later constant-descriptor/revision-record design proposed in U00. Old
clients can preserve the carrier but do not validate or execute its platform
semantics. `carrier()` is full-snapshot serialization, **not application of a
selective projection plan**. Native-roundtrip source capabilities are refused.

`read_source(bytes, SourceJson|ExchangeJson, limits)` requires an explicit format.
A source wrapper is not a `.smem` native database. An exchange source must contain
the exact profile extension; missing/duplicate/reserved/required or hash-invalid
profiles are refused. An imported carrier preserves its original extension bytes
and position when re-emitted. The original source-file bytes remain accessible
through `Snapshot::original_input()`. API serialization of a source wrapper uses
the typed model; it does not promise original JSON whitespace or member order.

## Source-bound plan and loss preview

`smem.platform-projection-request/0` names target semantic_carrier or text_view,
a nonempty explicit selection of internal revision references, history policy
selected/ancestors/all_retained and explicit representation IDs. Empty selection
never means all. Ancestors/all_retained expand only the explicitly selected
objects' retained history. Dependencies, other source objects and representation
parents are never silently included. Duplicate/unknown selections are errors.

`read_request(bytes, limits)` binds the exact request SHA256. `plan(snapshot,
request, limits)` returns `smem.platform-projection-plan/0`, a deterministic plan
with origin, source model hash, request hash, mapping version, selected-reference
fingerprints, dependency dispositions, representation states, prospective losses
and bounded findings. Missing required dependencies, selected representation
sources/owners/parents outside selection, external representation sources,
unavailable outputs and missing text block the plan. Optional dependencies outside
the selection remain review findings. Stale/historical output is named explicitly;
U01 does not refresh it or claim equivalence.

The semantic-carrier target describes prospective model preservation. The text
view uses only existing Revision.text, never inferred JSON rendering, OCR, embedding
inversion or model output. Its losses enumerate raw originals, structured data,
object fields, provenance, timestamps, attachments, graph, vectors, opaque
extensions, profile semantics and revision identity. Scope omissions separately
count unselected objects/revisions/representations/dependencies and unselected
graph/vector/attachment components. These are planning counts, not a confirmed
output file or a complete privacy-closure proof. In particular object fields and
opaque extensions can contain cross-object information; safe selective output
requires U07. No arbitrary "ack loss" can turn this plan into an import.

All successful plans are review_required or blocked. Source claims unverified,
lifecycle unsupported and target not executed remain explicit findings. Every
safety flag is false: native import/mapping, writes, projection execution, platform
execution, model calls, lifecycle application, authentication, source authority,
loss-ack override, privacy-closure verification and secret-safety verification.
Privacy/secret safety remains an explicit unverified finding. Credentials and
passwords are not profile control fields and must be excluded before an eventual
export; U01 does not detect or sanitize arbitrary original data. conformance_awarded is null. A successful process exit means
planning completed, including a blocked plan.

`verify_plan(snapshot, request, plan, limits)` recomputes and compares the entire
plan. Whitespace changes in source/request, target/selection/history changes,
modified findings/flags, mapping changes and forged IDs fail binding verification.
`check-platform-plan` can verify a blocked plan: binding_verified is **not** approval.
There is no apply/publish/native target, trust/key option or --ack-loss bypass.

SHA256 domains: file origin hashes exact input bytes; PortableMemory origin hashes
the exact verified inventory and exact mapping bytes; the model hash is SHA256 of
the typed Source serialized by this version's serde model. Reference/dependency
fingerprints hash their typed JSON values. plan_id hashes the complete serialized
Plan with plan_id set to the empty string. These are version-bound local model
fingerprints, not JCS, signatures or source authentication; cross-language writer
canonicalization remains open. Plans contain no original IDs, titles, data text or
URIs. Fingerprints remain correlatable and guessable; they are not anonymization.

## Passive PortableMemory bridge

`smem-convert::platform::read_portable(ROOT, mapping_bytes, limits)` uses the
existing hardened `portable_memory_view::read` once. It maps only from that owned
snapshot; no second directory open is used to retrieve record contents. An
explicit `smem.platform-portable-map/0` binds inventory SHA256, adapter/platform
metadata and entries with exact path, one-based line, exact record SHA256 including
LF, caller-chosen identity, platform kind, revision/representation ID and optional
direct string text_field. No source authority, stable ID or platform type is
inferred from generator, digest, path, source name or a PortableMemory core record.

Blocked source analyses, invalid/opaque selected records, duplicate locators,
unknown lines, changed hashes and non-string text selections are refused. A
PortableMemory test_result assignment needs an explicit test-claim adapter and is
currently refused. Each mapped record gets one original representation and exact
Raw/lexical Value data; no history, dependencies, vectors or platform behavior is
invented. Scopes are incomplete with deletion semantics false.

The origin includes total/mapped record counts and source-file count. Losses name
unmapped source records, all untransferred PortableMemory semantic mappings and
original archive files not emitted as files. This is not a full archive backup:
manifest/signature/checksums/opaque embeddings and source lifecycle are not promoted
to the new model. Tombstones, secretRefs, procedures, context, preferences and audit
remain inert source data. Their records do not become deletion instructions,
settings, prompts, vault references, grants, training jobs or platform calls.

## CLI and resource boundaries

```
smem-convert plan-platform source-json INPUT REQUEST
smem-convert plan-platform exchange-json INPUT REQUEST
smem-convert plan-platform portable-memory ROOT MAPPING REQUEST
smem-convert check-platform-plan source-json INPUT REQUEST PLAN
smem-convert check-platform-plan exchange-json INPUT REQUEST PLAN
smem-convert check-platform-plan portable-memory ROOT MAPPING REQUEST PLAN
```

All output is JSON on stdout; no destination file is opened for writing. The CLI
uses existing safe regular-file readers. The PortableMemory root retains all
existing no-follow/path/link/integrity limits. The selected root and readers do
not provide an atomic filesystem snapshot or OS-I/O preemption.

Per pure API call, hard ceilings can only be reduced by caller Limits: 64MiB input
and decoded data, 100000 objects/selections/representations, 200000 dependencies/
source references, 1M parser values/edges, typed data depth32, control-wrapper depth
at most96, aggregate string budget8MiB in the base model and identity components
1024 bytes. At most4096 findings are emitted; overflow returns an error requiring
a narrower selection, not a truncated apparently safe plan. Cooperative cancellation
and a 30-second ceiling apply. The CLI reduces remaining time between stages;
no blocking filesystem operation can be preempted by this cooperative deadline.
Untrusted parsing/serde allocations are bounded by source bytes and structural
caps; no general-purpose sandbox or secret detector is claimed.

## Verification scope and remaining work

Public synthetic source/request fixtures cover all twelve types, shared definition
references, history, six representation kinds, exact values and inert bytes. Studio
qualification and independent negative cases are recorded in the U01 handoff.
No native write, Import78 adoption, SchallOS SSC/SSD commit, provider operation,
actual test execution from a TestClaim, privacy filtering, redaction, trust setup
or new foreign-format conformance was performed. Unchanged SDK components reuse
only their previously source-bound evidence. U02/U03 and the rest of the universal
architecture remain open; releaseQualified=false and public_release=false.
