# Typed passive Portable Memory view, profile 1

Implemented 1 December 2026. `smem-convert view-portable-memory ROOT` reads one
explicit, already unpacked directory through the existing hardened inspector and
analyzes the same owned byte snapshot. It emits only a bounded summary report
`smem.portable-memory-view/1`, with `inspection` and `analysis` sections. It does
not emit record contents, original IDs, secret previews, URIs or metadata values.
No output/apply/trust/ack-loss option exists. Exit success means analysis completed;
`analysis.status` can still be `blocked`. Even `review_required` never permits import.
Integrity/framing/limit failures return an error without a success report.

## API and source domains

`smem-exchange::portable_memory::analyze(files, limits)` is a pure, database-free
analysis of supplied bytes. It performs no filesystem/network access and does
not itself authenticate or verify manifest integrity. Its report explicitly sets
`integrity_validation_performed=false`. `smem-convert::portable_memory_view::read`
combines it with the no-follow directory reader and requires identical inventory
hashes. The old `inspect-portable-memory` behavior/report remains unchanged.
The private snapshot-returning reader avoids reopening files between these steps.

`Archive` owns every original file byte, including manifest, CHECKSUMS, optional
signature, embeddings and opaque kinds. Its records retain path/one-based line,
byte offset/length and SHA-256 of exact record bytes **including LF**. Use
`Archive::original_record` with a record from that archive to access those bytes.
This preserves byte domains, not filesystem owners/ACLs or an atomic root snapshot.
No foreign writer or export API is supplied.

The immutable source basis is MacPaw/portable-memory commit
`f341f0703d739edfdf94eba58e66a4cc7c925df7`, formats1.0.0/1.1.0.
All45 upstream originals, MIT text and52 prior review inputs remain unchanged.
The typed shapes derive from the pinned18 declarative schemas, not an executed
upstream SDK. The original source/license remain in the profile directory.

## Typed records and presence

All17 kinds have explicit Rust structs and Payload variants: category, chunk,
community, context, core, edge, entity, episode, episodeLink, fact, factLink, log,
preference, procedure, resource, secretRef and tombstone. Manifest/file inventory,
coverage and nested tombstone-derived fields also have typed structures.
Known required fields, primitive types, nested/string-array/string-map shapes,
nonnegative integers and tombstone operations are checked. Known invalid records
are `Payload::Invalid` with a diagnostic; they never silently become foreign
opaque records. Their source bytes remain available.

`Presence<T>` keeps Absent, Null and Value distinct. Null is accepted only for
pinned nullable properties. Unknown properties remain inert lexical `Value`s in
extensions; whole unknown kinds remain `Payload::Opaque`. All original bytes are
retained even when shape decoding fails. `unknown_fields_retained` counts extra
properties in typed manifest/file entries and known record/derived shapes; it
is not the number of fields inside wholly opaque payloads.

`ExactNumber::token()` preserves original JSON integer/decimal tokens without
IEEE-double conversion. Mathematical integer/nonnegative checks work directly on
mantissa/exponent digits, including UInt64 maxima and large exponents. This is
not a foreign canonical-number serializer. Known date fields require valid
Gregorian calendar dates, years1–9999, whole-second UTC
`YYYY-MM-DDTHH:MM:SSZ`; fractional/offset/leap-second encodings are rejected in
this bounded profile. Calendar/time checks are separate from AJV's disabled
format checks. Coverage and scopes, when supplied, are compared to episode
min/max eventTime and sorted distinct context IDs; incremental exports need since.

`pinned_field_shape_validation_performed=true` is deliberately narrower than
full JSON Schema or full semantic conformance. URI semantics, secret-safety claims,
canonical bytes, all provenance/lifecycle invariants, vector meaning and source
permissions are unverified. Draft1.2 visibility/all-kind-ext/provenance properties
remain unknown inert data, not adopted1.1 capabilities.

## Local identities and references

`LocalKey` is scoped to the current source view; it is not a trusted external
namespace or a native ID. ID-bearing records share the global-ID collision
check. Categories use name, preferences key, factLink/episodeLink use ordered
source/destination/linkType tuples in separate domains. Audit log uses ordered
line identity only; no external stable log ID is invented. Unknown kinds receive
no inferred identity. Empty key components and duplicate identities block the
view; duplicates never select a winner.

Explicit references cover context parents, episode context/vault/category data,
edge endpoints/evidence/supersession, fact evidence/supersession, link endpoints,
resource chunks, community members and inert audit targets/derived IDs. Fact
subject/object, actors, speaker, resource URI and embedding cache keys are not
silently inferred as graph identities. Reference states distinguish resolved,
missing, ambiguous and externally typed artifacts. Missing references can belong
to an incremental/partial source; they remain unresolved review data. Wrong-kind
references, reversed valid-time intervals and context/supersession cycles block
the view. Checks do not reconstruct historical state or activate tombstones.

## Abbildung, Verluste und Lifecycle

`mapping_limits` is a prospective per-kind assessment, not a converted bundle or
an acknowledgment-ready loss plan. It names possible target categories, retains
original bytes and always sets semantic_mapping_performed=false. Explicit blockers
cover unconfirmed source authority, unverified trust, missing native mapping,
bi-temporal supersession, deletion/redaction/no-resurrection, inert instructions/
settings/jobs, scope versus host authority, secret-access/safety limitations,
unresolved resource hashes/URIs, model/dimension/vector bindings and unknown kinds.
No actual conversion loss is asserted because no conversion takes place.

Every report denies native import, native mapping, lifecycle effects, source
writes and acknowledgment override. No L0/L1/L2/L3 award, authentication or factual
verification follows from a source claim, signature presence, typed field or hash.
There is no secret/keychain access, resource/schema download, prompt activation,
model call, job, rights change or Import78 candidate. Import78 alone retains
confirmation/adoption/save/recovery/undo for existing Memories.

## Limits and qualification

The existing read bounds remain:4096 files,8192 entries,64MiB total,16MiB per
file,1MiB manifest/record,100000 records, JSON depth32, portable ASCII paths.
The new view additionally limits retained JSON values to1000000 nodes **over the
whole manifest and all records**, references to200000, and emitted diagnostics
to4096 with an omission count. Caller limits can reduce them. Directory reading
and analysis share one cooperative30s budget and cancellation state. There is no
OS-level I/O preemption or atomic filesystem snapshot guarantee.

Final22 new Rust identities run on ARM and Intel/Rosetta; the same cases are not
44 distinct tests.19 affected reader regressions are bound to R2, whose reader/
wrapper bytes are unchanged in the final series. Final strict all-target Clippy
and normal CLI builds pass. The independent Python matrix covers72 scenarios
perCPU/144runs. Original schemas are evaluated independently by AJV8.17.1
Draft2020-12 strict, validateFormats=false, alongside the strict report schemas.
The1e9999 known-integer boundary is excluded from AJV record parity because its
JavaScript number becomes nonfinite; the exact-token Rust view retains it and
awards no full-schema/canonical qualification. Repeated schema documents are
hash-deduplicated in the evidence counts.

R1 passed the ARM cases then stopped at Clippy's Context-name shadow/nested-if.
R2 corrected these and marked forbidden coverage extras as shape-invalid. R3
added the global retained-node bound and passed22ARM cases, then stopped at a
new test initializer style lint. R4 only fixes that initializer and completes
both CPUs; the final independent matrix is bound to this runtime. Vorläufe bleiben
erhalten; no earlier overall green or double-counted identities are claimed.
All builds/tests/starts run only on Studio under the shared lock, Cargo offline/
locked/j2. Existing native/Import78 bodies and prior release archives are unchanged;
no fresh native write/adoption qualification is counted. No app/installer/public
release, installation, personal Memory, model or ERP operation is part of this block.
