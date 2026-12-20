# Independent productive SMEM validator, candidate 1

U03, 5 December 2026. `smem-validator-python/1` is a separate implementation of
explicit version-pinned portable validation profiles. It uses Python3.9+ standard
library parsing, exact numeric token strings, hashing/base64/IEEE decoding and its
own structural/reference/DAG/plan logic. It neither imports/calls the Rust SDK nor
runs external schemas/plugins/providers/processes. QA uses the SDK as an external
producer, not as the validator. Existing SDK/SMEM/Import78 code is unchanged.

## Fixed registry and claims

| Profile | Checked dimensions | Explicit boundary |
| --- | --- | --- |
| exchange-json/1 | Core shape, exact values, original/asset hashes, scopes/IDs/revisions, provenance/graph refs, vector tuples/data, inert extensions | No kind-specific business or extension semantics |
| exchange-jsonl/1 | Above plus ordered records, end counts, exact prefix SHA and independently encoded model SHA | Not an append/update/lifecycle log |
| exchange-markdown/1 | Above plus bound carrier, payload, view hash and exact pinned rendered view | No plain-Markdown fallback or vault semantics |
| smem-directory/1 | Generated manifest, canonical model bytes/model SHA, bound views/assets, selected paths/hashes | Unlisted entries are not opened or certified absent |
| markdown-selection-integrity/1 | Selected manifest shape, path/identity uniqueness, selected file hashes and Markdown UTF8 | Not a reconstructed domain model or Obsidian vault |
| platform-source/0 | Core plus all12 profile kinds, ancestry/representation DAGs, dependency/test/output bindings | Source claims, not SSC execution or transformation truth |
| platform-exchange/0 | Above with one exact inert namespace carrier and hash-bound Raw profile | Unknown optional extensions remain unvalidated/inert |
| platform-request/0 | File-source context plus exact explicit internal selection, history/representation request | PortableMemory-mapped source context remains unsupported |
| platform-plan/0 | Above plus independent full recomputation of selected history/dependencies/states/losses/findings/safety and source/request/model/plan hashes | File origins only; a correctly bound blocked plan is valid as a plan, never approval |
| portable-memory-integrity/1 | Closed descriptor-relative inventory, file bytes/hashes/checksums/digest, counts and JSON-object record framing for pinned1.0.0/1.1.0 | No17-type business/schema/calendar/coverage/lifecycle/bitemporal/signature/L0–L3 claim |

Unknown profiles, native input, unsupported versions/required capabilities and
required extensions fail closed. No format inference, plain-document downgrade,
URI/schema fetch or native reconstruction occurs. Known malformed profile data
never become an opaque-success fallback. A general core result validates optional
extension bytes and their hashes only; known Platform Memory semantics require its
explicit additional profile. `native-roundtrip/1` is outside these profiles.

The contract sources are the existing pinned local exchange/JSONL/Markdown/
directory/U01 specifications and foreign-profile pin. Source hashes are recorded
in `integrations/open-smem/validator/profiles.json`. This file describes evidence,
not code loaded from a source package. The runtime has a fixed built-in registry.
Changing a local schema file cannot activate validation/execution capabilities.

## API, CLI and result contract

`smem_validator.validate(profile, path, limits=None, cancel=None, source_path=None,
source_profile=None, request_path=None)` returns `smem.validation/1`.
`Limits` is immutable; only reductions of built-in ceilings are accepted.
The cancellation object is a caller-owned event, never data supplied by a file.

The Studio builds a standard-library zipapp `smem-validate.pyz`. Run isolated:

```
python3 -I smem-validate.pyz profiles
python3 -I smem-validate.pyz exchange-json/1 INPUT
python3 -I smem-validate.pyz smem-directory/1 ROOT
python3 -I smem-validate.pyz platform-plan/0 PLAN --source SOURCE --source-profile platform-source/0 --request REQUEST
```

`--max-bytes` and `--seconds` can only reduce the defaults. Source profile context
is source-json or exchange-json, explicitly selected by platform-source/0 or
platform-exchange/0. Related inputs use the same cooperative budget. Native
container/mapped-origin semantics are not obtained by presenting an unrelated
file source; unsupported mapped plan origins return unsupported.

Exit0 means valid for exactly the selected profile,1 invalid,2 unsupported,
3 limit/cancel/deadline,4 rejected I/O. Structural/encoding errors yield bounded
fixed diagnostic codes, never parser tracebacks/source excerpts. CLI parameter
usage is separate from validation reports. Hashes, profile IDs and aggregate
counts can remain correlatable; this is not anonymization.

Reports include implementation/profile/specification, exact input-file SHA or
selected/closed inventory SHA, independently encoded model SHA when applicable,
checked dimensions, counts, limits, diagnostic code and result. They expose no
input path, original IDs, data or URI preview. Reports set all native import/
mapping/write/execute/authentication/source-authority/lifecycle/privacy/secret/
ACK flags false, reference_sdk_called=false, database_backend=false and
conformance_awarded=null. Signature trust and optional-extension semantics are
not awarded. `profile_valid` is never an ecosystem, native, lifecycle, canonical
or privacy badge. A plan's validated_artifact_status may still be blocked.

## Parsing, integrity and resource model

Strict UTF8/no BOM, duplicate decoded keys (including escaped aliases), invalid
Unicode scalar escapes, trailing JSON and NaN/Infinity are rejected. Numeric tokens
are captured as strings by the second parser; no semantic number traverses an IEEE
float. Structural integers must use unsigned integer tokens and bounded ranges.
Tagged integer/decimal strings retain spelling/precision, float64 is finite exact
hex bits, vectors finite f32le. Missing optional control fields normalize according
to the pinned typed model, while absent map entries and typed Null remain distinct.

Model/plan digests implement the pinned struct order, sorted typed maps and exact
pretty/compact serialization of the respective specification. They are not a
general JCS implementation, signatures or source authentication. Original bytes,
prefix hashes, model hashes and request/source hashes are separate domains.
JSON member ordering of a parsed plan does not confer authority; full typed values
are compared, including bool-vs-integer distinction. Semantic/time/business claims
remain claims. No URI, procedure, preference, secretRef or opaque content is run.

Default ceilings64MiB aggregate input and decoded payload,1M parsed JSON values
aggregated across related inputs, a separate1M semantic-node counter,100000 records,
200000 references,4096 files, selected portable
ASCII paths of1024 bytes/16 components, JSON depth96 and typed value depth32.
Foreign integrity additionally uses8192 entries,16MiB per listed payload,1MiB per
record line and100000 total records. Thirty seconds/cancel are cooperative across
read/parse/validation phases. Preflight framing bounds precede stdlib JSON object
allocation. No atomic filesystem snapshot, OS-I/O/JSON C-parser preemption, strict
process-memory sandbox or universal secret detector is claimed.

File/root opens use NOFOLLOW/CLOEXEC/nonblocking flags, regular single-link checks
and observed descriptor identity/length/mtime/ctime stability. Directory paths are
descriptor relative with case/prefix/DOS/dot/absolute/traversal guards; symlinks,
hardlinks, FIFOs and special objects are rejected before content reads. Selected
container files are cached as one owned byte snapshot. The closed foreign profile
walks inventory and rejects empty/unlisted/unsafe objects; selected profiles never
traverse unlisted paths. Root ancestors retain ordinary OS resolution semantics.

## Corpus, independence and remaining gates

The public synthetic corpus includes hand-authored valid/invalid structures,
precision/presence/inert data, manipulation cases and separately generated SDK
carrier/plan goldens. Corpus paths/bytes/SHA and expected results are frozen in a
manifest; producer preparation is separate from runtime. SDK-created outputs are
checked by a validator that cannot invoke that producer. Cases with different
validation dimensions are named explicitly; source preservation and report schema
negative variants are checked separately. Preliminary failures remain archived,
never relabeled total success or added to final case identities.

All builds/tests/starts run only on the Studio under the common lock. The proof
records actual interpreter architecture, case lists/results, source/corpus/archive
hashes, limits/exclusions and report structure. Existing Rust/Native/Import78
qualifications are reused only for unchanged components; no unchanged mini-series
or fresh native adoption is claimed. No user database/model/app or private signing
seed is needed. Filesystem/interpreter qualification does not automatically extend
to other operating systems/physical devices.

U04 remains the portable single-file/container decision. Full foreign semantic/
privacy/lifecycle/bi-temporal validation, actual provider/SchallOS writes, trust,
canonical foreign writers, language bindings, file-specific rights/publication and
product/device qualification remain separate. releaseQualified=false,
public_release=false; no new FuE/BSFZ classification or time confirmation follows.
