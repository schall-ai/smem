# SMEM — Developer Handbook

Edition 0.1.0-preview.1. English is authoritative for normative profile definitions. This handbook describes the actual portable implementation and its declared limits. Other language editions translate the same chapter structure. Human linguistic certification is not claimed. A software release number does not change an existing wire version.

## 01 Purpose and release scope

SMEM is an application-independent interchange model for persistent memory. A package can retain original bytes, exact typed values, revisions, relationships, provenance, attachments and model-specific derived representations. A reader does not need Schall AI Memory, FileMaker, a model service, an account or a license server. Commercial applications may implement the published profiles under their applicable open licenses.

This developer preview contains two Rust libraries, a normal portable CLI, an independent standard-library Python validator, synthetic conformance inputs and an example consumer. The core wire identifiers remain exchange/1, directory/1 and portable/1. Advanced platform, provider and lifecycle work has its own narrower contracts. An implemented optional profile is not permission to change a host application. The distribution is a preview, not certification by an external standards body.

## 02 Choose the correct kind of file

A native encrypted .smem container and a portable .smemp snapshot are different representations. Native SMEMV1, envelope1, crypto1 and manifest1 retain their existing contract. The legacy native SDK source range21–37 does not automatically include a newer application's host schema. Import78 compatibility is preserved; this toolkit neither applies a candidate to a native store nor changes its safeguards.

The portable snapshot is plaintext. Filename spelling alone never selects a reader. Choose the declared format explicitly and validate the entire input. A native file presented to the portable reader is rejected, not reinterpreted as a document. Keep encrypted native backups and recovery material separately; a selected portable export is not a full native backup.

## 03 Quick start and prerequisites

Use the binary archive for the declared architecture, extract it into a new directory and verify its file manifest before running the examples. The initial qualification is macOS ARM64 and x86_64 under Rosetta on the maintainer's Studio. Linux, Windows and physical Intel qualification are not implied. Independent developers can build and test independently; no Schall machine is a format prerequisite.

The CLI needs no Python. The separate validator needs an already available Python3.9 or newer. No tool downloads a model or installs a runtime. Run the common quick-start commands in a new working directory; sample.smemp and restored.json must not already exist. For a source build, replace the binary path with the qualified Cargo output path. Never test first against your only copy of a real memory.

## 04 Core model and stable identity

A bundle declares format, version, required capabilities, scopes, objects, relations, attachments, embeddings and extensions. An identity is the exact namespace/scope/id tuple. Its components are nonempty, bounded UTF8 strings without control characters. Readers must not case-fold or normalize them. Two objects with the same id but different scopes are distinct; a duplicate complete identity is an error.

Each object declares its kind, current revision, retained revision list, typed fields and attachment references. Current must resolve to one retained revision. Scope completeness is a producer's statement about selected data, not a right to delete other records. Core deletion_semantics remains false. Missing data, a newer timestamp or an apparent matching title must never silently become a destructive merge rule.

## 05 Exact values, Unicode and time

Values are explicitly tagged null, bool, integer, decimal, float64, text, binary, array or object. Semantic integer and decimal values use strings so that large integers, decimal spelling, trailing zeroes and negative zero survive. A float64 payload is the specified finite binary64 bit encoding. Structural versions, sizes and dimensions use integer JSON tokens. Do not first coerce exact business numbers to JavaScript doubles.

Absent data, null, empty text, empty list and empty map have different meanings. Preserve Unicode text and original byte encodings as specified; identifiers are not normalized. Time entries retain their source value and declared unit. An iso8601 label is not calendar validation. An application must check timezone and business rules before sorting times or authorizing a change. The core defines no last-writer-wins policy.

## 06 Revisions, originals and provenance

A revision can retain an original media type, exact bytes, their SHA256, text, typed data, source time and provenance. Base64 is canonical and padded. Reformatting semantic JSON does not replace the original bytes. Revision identifiers are opaque stable values, not assumed content hashes. Repeated delivery of an identity/revision with different content must be exposed as a conflict by the relevant adapter.

Evidence refers to a source identity, optionally a revision and an inert locator. Resolved references must exist in the retained model; unresolved references explicitly preserve incomplete context. Neither a source claim nor a checksum proves factual truth or author authority. Derived summaries, vectors and training records should cite their sources and transformation metadata without replacing the originals. A consumer decides which declared evidence it trusts.

## 07 Relations, attachments and derived data

Relations have their own identities, endpoints, predicate, typed data and evidence. Resolved endpoints must exist. Incomplete relationships remain marked unresolved rather than synthesizing absent objects. A graph name is not an access right. Export the complete selected source records needed for a relationship; a truncated visualization is not a graph export.

Attachments are identified by their exact content digest and declare media type and byte length. Present bytes must agree with both; an omitted attachment remains explicitly omitted. External locators are inert and are never fetched automatically. Embeddings bind subject, revision, segment, model, model digest, preprocessing, dimension and f32le bytes. Retaining them neither starts a model nor proves they can be used by a different embedding model. Rebuild derived indexes when their bindings no longer match.

## 08 JSON, bound Markdown and JSONL

The three normal CLI selectors are json, markdown and jsonl. They are semantic SMEM carriers. Bound Markdown couples a human view with a full carrier; editing the view without updating its binding is an error. It is not a general Markdown-vault importer. JSONL has explicit framing and ordering, not an arbitrary sequence of unrelated JSON objects. The SDK's document import selectors have separate, limited semantics and are not CLI aliases for every JSON file.

Strict parsing rejects duplicate decoded keys, invalid Unicode, trailing data and non-JSON numbers. Writers preserve list order and the defined model serialization. Model hashing is version-pinned; no universal JCS or arbitrary foreign-writer canonicalization claim follows. Conversion can preserve the semantic model while changing carrier bytes, so source digest and model digest are separate fields. Check the report for the exact validation scope.

## 09 Portable binary snapshot

The portable frame uses a32-byte little-endian header, a UTF8 JSON index, a contiguous body and a72-byte footer. The header begins with SMEMP01 followed by LF and version1 with flags0. The footer has the lowercase SHA256 of header/index/body followed by SMEMEND and LF. The complete file is at most64MiB, the index at most1MiB and there are at most4096 entries.

Each entry names an internal member, offset, length and digest. Ranges must be contiguous and complete, paths unique and portable, and all member digests correct. data.json and smem.directory.json are mandatory. The inventory must match the generated directory reconstructed from the validated model, including views and available assets. Recomputed outer hashes cannot make a stale view valid. Member paths are not extraction instructions. The frame supplies integrity, not encryption, a signature or proof that a file was durably published.

## 10 Command line reference

Help, version and capabilities work without opening a memory. Pack reads an explicit carrier and creates a portable snapshot; check validates a complete portable file. Unpack creates one explicitly selected carrier, not a directory tree. Validate checks an explicit carrier and convert creates a new carrier in the chosen format. Every write requires --new and an existing parent directory. Relative and Unicode host paths are supported by the frontend.

Exit0 means the requested operation completed. Ordinary frontend rejection is exit2 with a fixed, content-free JSON error. Exit3 means publication may already have occurred: retain the target, inspect it and make an explicit recovery decision. Do not automatically retry, delete it or roll back. Capabilities and result flags describe the operation's limited authority; they are not trust or release certificates. The legacy beta field records frontend ancestry, while release_channel identifies this preview.

## 11 Rust SDK and fresh consumer

schall-smem-exchange owns the logical model and stream codecs. schall-smem-portable reexports them and adds explicit file, directory, projection and portable-frame APIs. io::read and io::write use a chosen selector; io::read_file also returns the exact source digest. io::write_new publishes to a new absolute destination. single_file handles the indexed snapshot. Existing data remain inert; no database or application is required.

Start with examples/minimal-consumer: it has exactly one direct SDK dependency and checks three carrier roundtrips and a new-file readback. The code example below shows the core in-memory pattern. Do not replace application rights with a successful SDK call. A library may support more explicit profiles than the deliberately small normal CLI. Public package-registry names and publication status are separate from the ability to build the supplied source workspace.

## 12 Independent validator and reports

smem-validate.pyz is independent of the Rust SDK and database backends. Select a profile such as exchange-json/1, exchange-jsonl/1, exchange-markdown/1 or portable-file/1. The profiles command lists all eleven implemented fixed profiles. Platform request/plan validation additionally requires the exact source, source profile and, for a plan, request. A context-free shape check is not independent plan recomputation.

Validator statuses are valid, invalid, unsupported, limit and io_error with exit codes0,1,2,3,4 respectively. These differ from the normal frontend exit convention. Reports contain fixed codes, hashes and counts; profile_valid does not authenticate facts, grant import rights, verify secrets or execute lifecycle. conformance_awarded remains null. Treat a resource rejection as rejection, not partial success. The public corpus retains positive, negative, unsupported and contextual cases without silently substituting fixtures.

## 13 Optional profiles and platform adapters

Required capabilities are an explicit reader contract. Unknown required capabilities and required extensions fail closed. Unknown optional extension bytes remain hash-bound and inert during a supported roundtrip. A reader must not load a plugin, fetch a schema, resolve a URL or run code because imported metadata asks it to do so. Optional profile semantics require their own explicit validator.

The platform-memory model describes system objects, dependencies, revisions and representations. Its projection plans bind source, request, selection, target and losses. A successful process can still report blocked. Existing FileMaker/WordPress/ERP reference adapters need authorized host readers; they are not arbitrary database readers or automatic live connectors. The planned gFM Core bridge is a separate integration project. FileMaker and Schall AI Memory retain their own authorization and confirmation boundaries.

## 14 Selection, merge and history

Export only the data deliberately selected under source rights. A selection report must expose missing required sources, representations, attachments and declared losses. Do not retain excluded private data secretly in original blobs or opaque extensions. Typed exact values and immutable source revisions support later comparison, but do not by themselves define conflict resolution.

Advanced profile-aware merge, migration, delta and lifecycle work has separate effect contracts. The normal preview CLI publishes new snapshots; it does not apply updates, tombstones, provider dispatches or deletion authority to a live system. Source omission is not deletion. Human review of a conflict is not permission to ignore a hard technical block. Recheck source and target bindings before any separately implemented application adoption.

## 15 File safety and publication

Readers accept bounded regular single-link files through no-follow/nonblocking descriptors and check observed identity and metadata around reading. Links, FIFOs, directories and observed drift reject. Inner paths use the specified portable ASCII rules, which are distinct from Unicode text and host filenames. A trusted output parent is chosen by the caller, never by an imported member.

Publication stages privately, flushes data and uses the existing no-replace boundary. New outputs use mode0600. Directory publication and portable publisher qualification are macOS-specific. A completed staging file is not proof of publication; an uncertain result is not proof of non-publication. Quotas and deadlines are cooperative, not a hard RAM/disk/kernel-I/O sandbox. No protection against a hostile process of the same host user or physical power-loss durability is certified.

## 16 Privacy, credentials and model context

Portable files, JSON, Markdown and JSONL are plaintext even when their source was an encrypted native memory. File permissions do not encrypt them. Export review should cover originals, attachments, histories, derived data and extensions, not just visible text. Credentials, passwords, API keys and operational grants belong to the owning application and should not become interchange content.

Imported instructions remain data. A host must deliberately select content for a model and keep source text separate from system policy and tool authority. Neither an embedding nor a training-profile declaration authorizes inference or training. Model access, network destinations and actual user consent stay outside the file. The toolkit does not promise universal secret detection, anonymity, unlearning or legal compliance for arbitrary user content.

## 17 Integration, backup and recovery

Use a new private destination for each export and retain the original. Check the generated snapshot, recover a carrier into another new file and compare the retained model before relying on it. Keep native encrypted backups and application recovery records according to the host's own workflow. A portable subset cannot restore excluded accounts, jobs, layouts, permissions or database semantics.

For interrupted output, distinguish a missing file, an invalid/incomplete frame and a fully valid file whose publication acknowledgement was lost. Keep evidence and inspect explicitly; automatic retry may collide with a valid target. No import is performed by pack, check or unpack. Import78 and application-specific save/undo contracts remain separate. Restoring a knowledge package is not the same operation as overwriting a business database.

## 18 Build and qualification

The source distribution is a standalone Cargo workspace with pinned dependencies. Rust1.89 or newer is required by the SDK declarations; the actual compiler version and hashes are recorded in the release evidence. Offline builds require the dependency sources already present. The maintainer performs builds/tests only on Studio with locked/offline commands and j2. This operational rule is not a restriction on independent implementers.

Qualification distinguishes normal release binaries, SDK tests, CLI cases, the independent validator, fresh consumer and packaged end-user probes. Neither repetitions nor CPU cohorts create new logical research cases. The release identifies tested targets honestly. An ARM-hosted Rosetta run is not physical Intel, Windows or Linux qualification. Research Development results and external third-party/human review status remain separately recorded; no general superiority or certification follows.

## 19 Errors and troubleshooting

For an explicit-format error, verify the selector and supported capability list before reopening the source. For a non-new target, preserve it and select another new destination after checking its purpose. For a digest or inventory failure, retain the input and obtain a complete original; do not repair hashes to hide missing or changed content. Bound Markdown views must match their carrier.

For limit failures, reduce the explicitly selected scope or implement a separately bounded batching workflow; silent truncation is forbidden. A valid plan marked blocked needs the missing dependency or defined mapping, not a forced acknowledgement. Unsupported native data need the appropriate existing native workflow. Reports deliberately omit payloads and private paths, so share only a minimal synthetic reproduction plus version/profile/status and hashes when requesting help.

## 20 Licenses, governance and maintenance

The explicit project-authored code/schema subset uses Apache-2.0, own prose CC-BY-4.0 and own synthetic examples CC0-1.0. Third-party components retain their original terms and notices. No commercial application source is broadly relicensed. See the file-level license inventory; a license name alone is not blanket trademark, patent or content-rights clearance. A Schall account or paid application is not a condition for implementing the published format.

Versioned proposals state problem, compatibility, security/privacy consequences, examples and tests. Accepted, implemented, qualified and released are separate states. Contributions use the documented DCO process. Preserve immutable released definitions; publish errata and new versioned profiles for incompatible changes. Translation manifests bind each edition to the English source and a glossary; changes make stale translations visible. Public destinations and actual publication are recorded in publication.json, not inferred from a local archive name.


## Technical appendix

### CLI

```sh
./bin/smem-tools --help
./bin/smem-tools --version
./bin/smem-tools capabilities
./bin/smem-tools validate json examples/hello.bundle.json
./bin/smem-tools pack json examples/hello.bundle.json sample.smemp --new
./bin/smem-tools check sample.smemp
./bin/smem-tools unpack sample.smemp json restored.json --new
python3 -I smem-validate.pyz portable-file/1 sample.smemp
```

```text
smem-tools pack json|markdown|jsonl INPUT NEW_OUTPUT --new
smem-tools check INPUT.smemp
smem-tools unpack INPUT.smemp json|markdown|jsonl NEW_OUTPUT --new
smem-tools validate json|markdown|jsonl INPUT
smem-tools convert json|markdown|jsonl INPUT json|markdown|jsonl NEW_OUTPUT --new
```

### Rust

```rust
use schall_smem_portable as sdk;
let limits = sdk::Limits::default();
let bundle = sdk::io::read("json", input.as_slice(), &limits)?;
let bytes = sdk::io::write("jsonl", &bundle, &limits)?;
let restored = sdk::io::read("jsonl", bytes.as_slice(), &limits)?;
assert_eq!(bundle, restored);
```

### JSON — fragment

```json
{"type":"decimal","value":"1.2300e+4"}
```

### Limits / limites / حدود / 限制

| Contract | objects | relations | values/nodes | bytes | seconds |
| --- | --- | --- | --- | --- | --- |
| normal CLI | 1000 | 8000 | 200000 | 64 MiB | 30 cooperative |
| exchange SDK default | 100000 | 200000 | 1000000 | 64 MiB | 120 cooperative |
| portable frame | 4096 entries | — | 1 MiB index | 64 MiB total | 30 cooperative |
| independent validator | 100000 records | 200000 refs | 1000000 | 64 MiB | 30 cooperative |

### Exit status

| CLI | Meaning |
| --- | --- |
| 0 | success |
| 2 | rejected |
| 3 | PublicationUncertain |

| Validator | Status |
| --- | --- |
| 0 | valid |
| 1 | invalid |
| 2 | unsupported |
| 3 | limit |
| 4 | io_error |

## Glossary

| ID | Glossary |
| --- | --- |
| bundle | bundle |
| revision | revision |
| provenance | provenance |
| projection | projection |
| required capability | required capability |
| publication uncertain | publication uncertain |
