# SMEM DB-free Portable SDK and CLI, candidate API 1

Implemented in U02, 5 December 2026. Package `schall-smem-portable`0.1.0 provides a
portable reader/writer/planning facade and the separate `smem-portable` executable.
It depends on the existing exchange model, general Rust serialization/integrity
libraries and filesystem/UUID support. It has no Core/Native/Converter/App or
SQLite/SQLCipher/OpenSSL database dependency, no native backend feature and no
application/credential/license/model requirement. No public release or new native
adoption/conformance qualification follows from this block.

## Components and reuse

`smem-exchange` remains the unchanged DB-free logical model/validator/stream-codec
implementation. `smem-portable` reexports it as `exchange`, and its Platform Memory
model as `profile`. New filesystem/CLI adapters are separate from logical data.
Directory packages, passive PortableMemory inspection, its private snapshot reader,
typed view and explicit mapping bridge now have one shared implementation in the
Portable SDK. Legacy `smem-convert` module paths reexport the same public types and
functions. No copy of the hardened directory/manifest/snapshot traversal runs in
parallel with the old implementation.

The legacy converter and native SDK remain separate packages. Its `files::input`
policy used by native functions is retained. Its publisher reexports the identical
new-file publication implementation. Its native probe uses the same bounded prefix
snapshot, then the unchanged existing core header refinement. The portable probe
has no core dependency: native signatures are explicitly unsupported/unconfirmed,
with `PORTABLE_NATIVE_BACKEND_UNAVAILABLE`, no chosen format or authentication.
`probe::file_sample` is an explicit raw-prefix API for trusted refiners; callers
must not print its bytes as a content-free probe report. No registered adapter or
plugin is invoked by detection.

## SDK API

- `io::read(format, input: Read, limits) -> Bundle`: explicit existing adapter ID.
- `io::write(format, bundle, limits) -> Vec<u8>`: explicit export-capable adapter.
- `io::read_bytes(path, limits) -> Vec<u8>`: exact regular single-link source bytes.
- `io::read_file(format, path, limits) -> (Bundle, source_sha256)`.
- `io::write_new(format, bundle, path, limits)`: existing safe atomic no-replace publication.
- `directory::{encode,read,publish}`: existing bound directory/selected-Markdown semantics.
- `portable_memory::inspect`, `portable_memory_view::read`: existing passive byte snapshot.
- `platform::{read_source,read_portable}` and `profile::{read_request,plan,verify_plan}`: U01 planning only.

Input selectors are checked before stream/file reads. Supported registry IDs are
json, markdown, jsonl, json-document and jsonl-document; the latter two are import
only. The library does not guess formats. Directory profiles are explicitly chosen
through their own methods. `auto` and native formats have no default adapter.
Unknown required exchange capabilities still fail closed; optional opaque data
remain inert. Generic exchange data can preserve legacy-profile bytes but cannot
open/reconstruct a native database, grant rights or install a provider.

A selected portable file is opened no-follow, close-on-exec and nonblocking. It
must be a regular single-link file. Bounded reads verify observed length and
fd identity/mtime/ctime/link count before/after, with cancellation checkpoints.
Symlinks/hardlinks/FIFOs/directories and observed changes fail. This strengthens
portable source/control reads; it does not change the legacy native input helper.
No atomic filesystem snapshot or OS-I/O preemption is promised. Parent resolution
has ordinary OS semantics. Existing hardened directory/PortableMemory limits and
single-snapshot/no-second-reopen guarantees are retained unchanged.

New files retain the prior absolute-target requirement, private0600 staging file,
fsync and atomic no-replace hard-link publication; existing destinations are never
replaced. Directory publication retains the existing macOS no-replace procedure.
Logical data remain byte/model exact according to their existing profile contracts;
no canonical JSON/JCS or source authentication is inferred from integrity hashes.

## CLI and authority boundaries

`smem-portable capabilities` emits `smem.portable-sdk/1`: database_backend,
native_backend, native_import, application_required and model_calls are false;
conformance_awarded is null. The report names explicit formats, passive foreign
mapping and macOS-only filesystem qualification. A capability report is not a
substitute for dependency/source/runtime evidence.

The portable CLI exposes existing validate/convert/directory/probe/passive-view,
U01 plan/check, and generic exchange edit/merge commands. Argument contracts are
listed in its README. Generic edit/merge publishes new portable carriers, not
native data. It does not repair/remap immutable Platform Memory profile snapshots.
There are no from-native/to-native/native-edit commands, passfile arguments,
native workspaces or auto-import route. Unsupported commands/selectors fail before
source I/O. No native adoption or acknowledgement can be obtained from a plan.

U01 plans keep all native/write/execute/auth/trust/lifecycle/privacy/secret-safety
flags false. A successful process exit may still carry blocked. Binding verification
is never import permission. The old selected Markdown-directory --ack-loss remains
confined to that prior portable conversion contract, with no lifecycle/secret or
native bypass. Credentials/passwords/keys/grants are not SDK execution inputs;
arbitrary original data still require a separately qualified export/privacy gate.

## Fresh consumer and proof scope

The example `portable-minimal-consumer` has its own workspace and one direct SDK
dependency. The Studio qualification copies only the exchange/portable crates and
consumer into a fresh source root; core/native/converter/app source directories are
physically absent. It builds with fresh ARM and Intel target directories, pinned
existing offline Cargo sources, locked builds and j2. Metadata/tree must contain
no database/app/native packages; linked libraries are checked without conflating
the executable's own pathname with dependency names. Runtime clears HOME/app
environment and uses explicit public synthetic input/output paths.

The consumer verifies three exact stream roundtrips, no-clobber/private files, a
bound directory roundtrip and U01 plan binding. An independent Python CLI oracle
checks model/original reconstruction, old/new portable report parity, missing
native commands, explicit format gates, file safety and unchanged inputs. A
separate structure checker tests capability booleans and inadmissible variants.
Final source/lock/binary hashes and exact listed/pass identities are in the U02
handoff. Preliminary collector failures remain documented and are not retagged
as successful full runs or added to final case counts.

Filesystem qualification is macOS ARM and Intel/Rosetta on the Studio. Windows,
Linux, physical Intel devices, language bindings, a second production validator
(U03), canonical foreign writers, providers, profile-aware merge, actual selective
projection/privacy, lifecycle/bi-temporal trust and publication remain open.
Existing SMEMV1/Hülle1/Krypto1/Manifest1, SDK21–37 and Import78 contracts are retained.
No Source39/EP3 or other host change receives native SDK qualification here.
