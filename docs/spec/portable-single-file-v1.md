# Portable single-file snapshot 1 — candidate specification

U04, 5 December 2026. `smem.portable/1` is a DB-free, uncompressed indexed snapshot
carrier for the **existing generated `smem.directory/1` package**. It contains the
full `smem.exchange/1` model, retained originals, graph, vectors, attachments and
inert optional extensions. It does not import a native database, materialize a
platform, reconstruct lifecycle, apply a projection plan or confer authority.
The separate native `SMEMV1` envelope/crypto/manifest and SDK21–37 are unchanged.
This candidate is locally delivered, not a public release or a registered MIME type.

## Wire layout

All lengths/offsets are unsigned little-endian integers. File length must equal
`32 + index_bytes + body_bytes + 72`, without padding, suffix, concatenation or gap.
The whole file is capped at64MiB, including overhead, regardless of larger caller limits.

| Offset | Bytes | Value |
| --- | --- | --- |
| 0 | 8 | ASCII `SMEMP01` followed by LF (`53 4d 45 4d 50 30 31 0a`) |
| 8 | 2 | Carrier version1 |
| 10 | 2 | Flags0; every other value unsupported |
| 12 | 4 | Header size32; no optional header tail |
| 16 | 8 | Index JSON byte count,1–1048576 |
| 24 | 8 | Body byte count, bounded by whole-file limit |
| 32 | index_bytes | Strict UTF8 JSON index, no BOM/duplicate decoded keys |
| 32+index_bytes | body_bytes | Contiguous exact member bytes |
| file_bytes−72 | 64 | Lowercase ASCII SHA256 of all preceding bytes |
| file_bytes−8 | 8 | ASCII `SMEMEND` followed by LF |

The footer detects incomplete or changed frames, not a signature, encryption or
proof of publication. A private staging file may be complete before publication.
Partial member/index reads never produce a full-validation result.
ZIP/TAR/native files are not inferred, decompressed, extracted or downgraded to
plain documents by this profile. `SMEMV1` and this magic remain distinct.

The index has exactly these fields (member order shown is the reference writer order):

```
{"format":"smem.portable-index/1","version":1,"profile":"smem.directory/1",
 "required":["smem.directory/1","smem.exchange/1"],"model_sha256":"…",
 "entries":[{"path":"data.json","offset":0,"bytes":123,"sha256":"…"}]}
```

This abbreviated fragment is not a valid complete inventory. Unknown fields,
versions, profiles, flags or required profile lists fail closed. There is no
compression, encryption, key, credential, module, symlink or executable-member option.
Container extensions require a separately specified version/profile; optional
**model** extensions remain inert and hash bound inside data.json.

There are1–4096 entries, strictly ordered by ASCII path. Each has exactly path,
offset, bytes and lowercase SHA256. Offsets are relative to the body start; the
first offset is0 and each next offset equals the previous end. Addition/length
conversion must be checked before indexing or allocation. The final end equals
body_bytes. Zero-byte members are allowed; nonempty ranges cannot overlap and no
unlisted body bytes exist. Duplicate/case-alias/prefix-colliding paths fail closed.
Paths use the existing portable ASCII spelling:1024bytes,16components,255bytes per
component, no empty/dot/dotdot/absolute/backslash/trailing-dot/DOS device name.
Paths identify memory members; they are never extraction destinations.

Both data.json and smem.directory.json are mandatory. The **entire inventory and
all bytes** must equal the deterministic generated directory package reconstructed
from the validated bundle: canonical data.json, canonical directory manifest,
bound views and materialized assets. Extra entries, altered views, missing assets,
stale manifests and foreign files are errors even with freshly recomputed outer
hashes. No additional blobs, hidden native payload or filesystem metadata can be
activated through index fields. An arbitrary binary original remains inert data.

Generated-directory canonical bytes retain the existing serde struct order and
sorted typed maps. data.json ends with LF; smem.directory.json uses pretty JSON
without a final LF. The index itself may use any otherwise valid member ordering/
JSON whitespace; its raw bytes are separately bound. No general JCS claim follows.
The existing core capability allowlist is unchanged. The native-roundtrip required
capability is explicitly unsupported by this portable carrier, even where an
optional native adapter elsewhere can handle it.

## Hash domains and independence

| Hash | Exact domain |
| --- | --- |
| Entry SHA256 | Exact selected member bytes |
| Index SHA256 | Exact UTF8 index bytes |
| Model SHA256 | Existing version-pinned pretty exchange serialization including LF |
| Frame commit | Exact32-byte header + exact index + exact body, excludes entire footer |
| Source SHA256 | Entire file, including footer |

Digest equality does not establish author, source authority, transformation truth,
privacy closure, secret safety or lifecycle permission. Multiple representations,
originals/derived data and optional profile metadata retain their existing logical
bindings. A generic container/core check does not validate optional Platform Memory
or foreign business semantics; those require explicit existing additional profiles.
The portable file is **plaintext**. No legacy encryption is silently reused or
weakened; native encrypted files retain their separate unchanged codec. Operational
keys/passwords are not part of this new wire contract. Arbitrary raw data can still
contain sensitive bytes; no universal scanner/secret-free export is claimed.

## SDK and CLI

`schall_smem_portable::single_file` exports encode/decode, chunked read, read_file,
write_new and export_new. Snapshot contains Bundle and an inspection report.
The DB-free SDK gains no dependency, native feature or app requirement. Existing
registry selectors, probes, stream adapters and commands remain unchanged; this
profile is selected explicitly. The existing probe is not an auto-selector for it.

```
smem-portable portable-pack FORMAT INPUT NEW_OUTPUT --new
smem-portable portable-check INPUT
smem-portable portable-unpack INPUT json|markdown|jsonl NEW_OUTPUT --new
python3 -B -I smem-validate.pyz portable-file/1 INPUT
```

Pack input FORMAT uses the existing explicit portable registry. Native/auto/unknown
selectors are rejected before source IO. Unpack writes **one explicit stream**, not
member paths or a directory. Every member is validated before an output is created.
There is no loss ACK, repair, resume, salvage, append/update/delete, provider call,
source authority setup or native adoption route. Unknown required model features
fail closed. Optional model extension contents are not executed or trusted.

The independent Python validator parses the binary frame, index/ranges/checksums
and full memory inventory separately from Rust. Its memory-only generated-directory
and exchange validator verify the pinned profile without a reference SDK, DB,
subprocess, network resolver, model or extraction. Runtime imports remain standard
library/local modules only. U03's ten profile bodies and corpus are retained;
portable-file/1 is an explicit eleventh profile. Invalid data never become a valid
opaque/document fallback. Reports expose fixed profile IDs, hashes/counts, not
member contents, input paths, original IDs or URI previews.

`smem.portable-inspection/1` reports fully_verified only for the complete carrier +
core/generated-directory bindings. All native/mapping/auth/source-authority/
lifecycle/privacy/secret/host-write/optional-extension-semantics flags remain false,
conformance_awarded null. Validator smem.validation/1 flags remain false as in U03.
No format-wide privacy, canonical foreign-writer, native or trust badge is awarded.

## Limits, publication and crash boundaries

The Rust profile clamps effective limits to at most the existing core defaults,
64MiB file/decoded bytes and30 cooperative seconds. Caller values can reduce these.
Index ≤1MiB/4096members, metadata depth ≤12; core budgets remain100000objects,
200000relations,1Mnodes,typed depth32,string8MiB. Parser/semantic passes retain their
own bounded counters; this is not a combined process-memory or CPU instruction cap.
The Python validator additionally retains its existing shared parsed-value/input
budgets. Chunked IO checks declared lengths before body allocation and checks an
exact EOF; complete validation currently buffers a snapshot and derived package.
There is no random-access partial-success API or zero-copy/constant-RAM promise.
Cancellation/deadlines are cooperative, not OS IO/C-parser/hash preemption.

File input is a single owned no-follow/nonblocking regular single-link descriptor
with observed device/inode/size/mtime/ctime/link-count checks. This is not an atomic
filesystem snapshot. Caller-selected root ancestors use ordinary OS resolution.
The output parent is caller trusted; imported member paths never choose it.

New outputs are mode0600 staging files in one opened parent directory, written and
fsync'ed before macOS renameatx_np(RENAME_EXCL), then parent fsync. No overwrite,
symlink following or temporary hardlink window. This block qualifies macOS ARM and
Intel/Rosetta, not other OS implementations. It does not promise a full ACL/privacy
audit, protection from a malicious same-user filesystem owner, or physical-power-loss
durability. Ordinary error/cancel before rename cleans its own staging file; abrupt
termination can leave a private stage. No automatic staging cleanup or replay exists.
Preexisting staging-name collisions must never be unlinked by a failed create.

Three controlled abrupt process exits (without Rust destructors) exercise during
write, before rename, and after rename. Before publication the target is absent;
after rename it is a complete single-link snapshot. Failure after rename/parent
sync can leave a complete target and yields publication uncertainty: inspect the
explicit target/hash, never infer rollback or blindly retry. These tests are not
physical power-loss tests or global filesystem transactional certification.

## Delivery boundary

The ADR compares a restricted ZIP_STORED QA candidate and the chosen indexed carrier
against identical public synthetic package bytes and named manipulations. The ZIP
prototype is QA only, not a supported production decoder or a general ZIP audit.
No upstream program, model, customer memory or private signing seed is required.
Actual executed cases/architectures/hashes/exclusions are in the U04 handoff and JSON.
All builds/tests/starts only Studio under the common lock, offline/locked/Cargo-j2.
Local work is editing, source snapshots, transfer, hashing, archive and documentation.

U05 SchallOS integration and U06 providers follow separately. Actual selective
privacy projection, merge/lifecycle/bitemporal/trust profiles, encryption/signing,
other OS/device qualification and publication remain open. No SDK38/39/native
adoption/Import78 qualification is extended. releaseQualified=false/public_release=false.
