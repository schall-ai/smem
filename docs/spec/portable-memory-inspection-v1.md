# Passive Portable Memory inspection, profile 1

Implemented 1 December 2026 in `schall-smem-convert::portable_memory::inspect`.
The command `smem-convert inspect-portable-memory ROOT` takes one explicit,
already unpacked directory and writes a JSON report to stdout. Exit success means
`integrity_checked` within this bounded profile. Failure produces no success
report. There is no apply, output-file, passphrase, trust-key or `--ack-loss` mode.
The command never invokes a registered exchange reader, native writer or Import78.

The immutable source basis is MacPaw/portable-memory commit
`f341f0703d739edfdf94eba58e66a4cc7c925df7`, formats 1.0.0 and 1.1.0.
Original specification, MIT license, schemas and public fixtures remain under
`integrations/open-smem/profiles/macpaw-portable-memory/1.1.0-f341f0703d73`.
The earlier profile review (see third-party/macpaw-portable-memory/license-review.json) remains the
source for licensing, canonicalization, lifecycle and draft-RFC findings.
No upstream executable SDK or generator runs in this implementation.

## Checks performed

1. Open the chosen root as a directory without following a final symlink. Open
   every child relative to retained directory descriptors, never via a reconstructed
   absolute path. Enumerate the complete bounded tree; reject symbolic links,
   hardlinked files, FIFOs, devices, sockets and other special objects. `fstatat`
   checks precede child opens; opens use NOFOLLOW/NONBLOCK/CLOEXEC. Check opened
   identities, metadata, name bindings and directory listings for observable changes.
2. Accept only the deliberately narrow portable ASCII spelling shared with the
   existing directory adapter: ASCII letters/digits/`._-`, no dot segments,
   trailing dot, device names, slash escapes, backslashes or absolute paths.
   Maximum path1024 bytes, component255, 16 components. Reject case aliases across
   all observed files and directories. No Unicode filename normalization is claimed.
3. Require root `manifest.json` and `CHECKSUMS`; allow optional `manifest.sig`.
   Select only exact versions1.0.0/1.1.0 and claimed levelsL0–L3. `files` entries
   contain portable paths, exact unsigned decimal integer sizes and lowerhex
   SHA-256. Supported data paths are `items/<kind>.jsonl`,
   `audit/tombstones.jsonl`, `audit/log.jsonl` and opaque `embeddings/...` files.
   No metadata self-listing. Every data file is listed once; every observed
   directory must be a required parent. Empty/unlisted directories also fail.
4. Check exact file sizes and SHA-256, including newline bytes. Construct sorted
   `<lowerhex><two spaces><path>\n` CHECKSUMS and require exact equality. Compare
   optional bundleDigest to SHA-256 of exact CHECKSUMS bytes. Absent and null
   remain different: a null digest fails.
5. For items/audit streams require nonempty LF-terminated JSON-object records,
   no blank lines/BOM/raw CR, valid UTF-8/JSON and no duplicate object keys,
   recursively. The shared lexical parser retains integer and decimal tokens;
   source numbers are never converted through a double or reserialized.
   Unknown vendor kinds receive the same object-framing check, no schema meaning.
   Embedding files are opaque hash-bound bytes. Count lines per kind, mapping
   audit/tombstones to singular `tombstone`, and compare declared counts. Missing
   streams mean zero; declared zero counts are accepted. Duplicate streams for
   one kind fail. Metadata sizes/counts use plain unsigned decimal integer tokens.
6. Report only fixed policy notices, safe relative inventory paths, exact hashes,
   byte/record counts, supported format and bounded source-level claim. Generator,
   record contents, instructions, secret references, URIs and key material are
   never projected into the report.

There is no atomic filesystem snapshot or OS-level I/O preemption guarantee.
The report binds the observed read state. A caller needing a transactional view
must supply an independently stable directory. No source write is performed;
`source_writes_performed=false` describes the inspector's actions.

## Bounds and report contract

At most4096 regular files including metadata,8192 total entries,64MiB input,
16MiB per file,1MiB manifest,1MiB record,100000 records,JSON depth32 and
1000000 parser nodes per JSON value. A shared cooperative30second deadline and
cancellation checks cover traversal, read loops and record processing; the lexical
parser also checks its limits. Supplied Limits can lower these caps. Directory
nesting is additionally bounded by the16-component portable path rule. An archive
file is rejected; extraction and traversal outside the opened root do not occur.
Root ancestor path resolution is the operating system's normal resolution; the
chosen root and all descendants are opened without following their final links.

Schema: `crates/smem-convert/portable-memory-inspection.schema.json`.
`inventory_sha256` is SHA-256 of compact UTF-8 JSON of the sorted path→exact
file-SHA256 map, including manifest, CHECKSUMS and optional signature. Entry
hashes always cover original bytes, not canonicalized or interpreted content.

All success reports set authentication, canonical validation, record-schema
validation, semantic validation, full validation, auto-import, native mapping,
tombstone application and source writes to false. `conformance_awarded` is null.
`source_claimed_conformance` is solely the manifest claim. A structurally invalid
upstream episode can pass this integrity-only inspection; a dedicated test makes
that boundary explicit. Coverage, scopes, timestamps, required record fields,
identities, references and embedding meaning are not validated here.

With no trusted keys configured, the source specification ignores signatures.
This command provides only that integrity-only mode. Even a malformed signature
is reported present/unverified, never authenticated. There is no API/CLI trust
option; trusted-key verification must be a separately implemented capability.
The earlier QA signature verification is not a runtime trust capability.

## Inert data and compatibility

Tombstones are counted, never applied. The receiver has no delete/redact ledger,
no no-resurrection guarantee, no bi-temporal supersession, and no L0/L1/L2/L3
award. Core/procedure/preferences/context/audit/secretRef records and URIs do not
become prompts, settings, jobs, credentials, rights or network requests. There is
no semantic Bundle, export, canonical writer, loss override or native candidate.
The broader unknown-field RFCs remain drafts, not adopted1.1 requirements.

SMEMV1, Hülle1, Krypto1, Manifest1, Schema37, ERP1, native Reader/Writer, all
existing explicit exchange adapters and Import78 bodies remain unchanged.
Import78 alone confirms/adopts/saves/undoes native candidates; this inspector
cannot feed it a candidate. The existing Import78 source-size guard is unchanged.

## Qualification

Nineteen unique new Rust identities run on ARM and Intel/Rosetta on the Studio;
CPU repetition is not additional coverage. Strict all-target Clippy and normal
CLI builds pass. An independent Python oracle checks reports and exact hashes
without importing the Rust SDK. Forty-four scenarios per CPU include three
unaltered upstream bundles, bigint/inert/vendor/embedding cases, deliberate
schema-limit examples, checksum/count/digest mutations and unsafe filesystem
objects. Eighteen success reports and144 forged permission/trust/conformance
variants yield162 strict AJV8.17.1 Draft2020-12 structure checks.

R1 passed19ARM identities then stopped at strict Clippy's redundant inode cast;
R2 removes that cast and completes both CPUs and the independent matrix. Both
runs are retained; R1 is not an overall pass. No fresh native write or Import78
adoption run is counted. Earlier component-bound compatibility evidence is reused
because those sources are unchanged. Builds/tests/starts run only on Studio,
under the shared lock, Cargo offline/locked/j2. No model calls, ERP operations,
installations, new servers, user Memory access or public release.
