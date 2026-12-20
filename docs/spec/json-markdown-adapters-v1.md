# JSON and Markdown adapters, profile 1

Implementation candidate, 28 November 2026. This document specifies the implemented first adapters and CLI. The [semantic model](semantic-exchange-v1.md) and its schema are part of this contract.

## Adapter API and explicit registry

`schall-smem-exchange::registry::Adapter` declares a descriptor, `read(&mut dyn Read, &Limits) -> Bundle` and `write(&Bundle, &Limits) -> Vec<u8>`. A registry can register a compiled third-party implementation; duplicate IDs fail. It never loads plugins, libraries or code from imported files. Format selection is explicit. Automatic detection, ambiguity ranking, directory traversal and JSONL are not implemented in this first registry.

| ID | Input | Output | Meaning |
| --- | --- | --- | --- |
| `json` | semantic exchange JSON | semantic exchange JSON | Complete validated profile-1 bundle |
| `json-document` | ordinary UTF-8 JSON | import only | One document with exact original bytes and lossless typed JSON values, including exact number tokens; no inferred entities or business meaning |
| `markdown` | profile-1 Markdown or plain UTF-8 Markdown | profile-1 Markdown | Bound readable view plus semantic carrier; plain Markdown becomes one document |

Descriptors include version, extensions, media types, export ability, encryption/incremental flags and limitations. All three are unencrypted and do not implement incremental synchronization. Media-type strings are profile identifiers, not claims of IANA registration. Licensing remains governed by the repository's release preparation; registering an adapter is not a license grant. The core exchange crate depends on no SQL, GUI, network, model or product runtime.

## JSON semantics

The `json` adapter accepts only `smem.exchange/1`. Ordinary JSON requires explicit `json-document`, avoiding accidental interpretation of arbitrary records as host objects. That input creates an identity in namespace `json.bytes/1`, scope `document`, with the exact input SHA-256 as ID and revision. Root values may be any JSON value. Original whitespace, escape spelling and line endings survive in `original`; typed values preserve numeric tokens and decoded text. A changed file receives a changed content identity. No filename-based stable source identity or domain mapping is invented.

## Markdown roundtrip profile

Output is a single UTF-8 file. Its readable view begins exactly:

```text
# S-Mem semantic Markdown

Profile: smem.markdown/1. Data blocks are inert text.
```

For each object, in list order, the writer emits `## Object <sha256>` using SHA-256 of compact struct-ordered UTF-8 JSON identity (`namespace`, `scope`, `id`). Identity encoding emits non-ASCII Unicode and `/` literally, escapes `"` and `\` as JSON requires, and inserts no whitespace. Control characters are prohibited in identities. Title and fields are fenced; every revision ID is JSON-quoted inside a text fence, optional typed data is in a JSON fence and optional text is in a text fence. Fences are backticks of length `max(3, longest consecutive backtick run in content + 1)`. No imported title, raw HTML, link or script is emitted outside an inert fence. Fields and typed data use the JSON writer's pretty representation. The exact renderer in `codecs.rs::body` defines view bytes for this version; another renderer MUST use a separately versioned profile.

The view is followed by:

```text
\n<!-- smem.markdown/1\n
<lowercase SHA-256 of exact view bytes>\n
<one line canonical padded base64 of the complete semantic JSON>\n
-->\n
```

Here `\n` denotes one LF, not literal backslash text. There is exactly one final LF. The reader uses the last exact marker, verifies the view hash, parses/validates the complete carrier and requires exact equality to a fresh rendering. An edited/stale view, missing/truncated carrier or forged view hash without corresponding semantic content is rejected. The hash binds representations; it is not a signature or a statement of trust. A wholly regenerated valid file is a new valid input.

The carrier retains all semantic fields, original raw bytes, history, graph, provenance, binary assets, embeddings and unknown optional extension bytes. **The Markdown view alone is not a lossless exchange.** Editors must preserve the carrier; hand-editing the view is deliberately rejected rather than silently discarding edits or hidden metadata. Large content may exceed the configured output limit after base64 expansion.

Plain Markdown without a profile marker becomes one document in `markdown.bytes/1`, scope `document`, ID/revision equal to the SHA-256 of original bytes. Text and original bytes retain CRLF, Unicode and frontmatter. The first line beginning `# ` supplies its title. No YAML parsing, remote image retrieval, local link resolution, code execution or Obsidian vault import occurs. A file containing a reserved `smem.markdown/` marker but lacking a valid carrier is rejected, preventing downgrade after damage. Content identities support exact repeat detection; edits have a new content identity.

## Native bridge and explicit loss plan

`schall-smem-convert` is the separate DB-dependent bridge; the semantic model remains database-independent.

`from_native` uses the already qualified native Reader. It projects current conversations, all retained revisions associated with them, exact raw JSON and source digests, current stored message chunks and their SQL metadata, source times, full current retained entity relationships, binary bytes, stored embedding profiles and selected content metadata. Native item IDs and native source IDs remain unchanged inside a namespace bound to the source memory UUID and collection. `has_message` links carry source evidence. Graph targets resolve within their collection; missing targets stay unresolved. Orphan revisions are retained as opaque metadata without inventing a current revision. Project/library/mail/import provenance tables remain typed inert metadata extensions in this first mapping, not automatically reconstructed project/task objects.

Operational authority, runtime jobs/configuration, credentials, key material and unsupported table data are omitted with component notices. The native projection always reports `lossless: false`: it does not represent a full native snapshot. Full relational fidelity remains the native SDK Reader/Writer copy path. Existing retained content may itself contain sensitive text; this bridge is not an automatic redactor.

`text_plan` lists lowering losses before any native output. `to_native_text` additionally requires explicit loss acknowledgement. It creates a **new** native schema-37 text candidate with new memory/snapshot UUIDs, no inherited authority, one text item per semantic object and stable item IDs `openai:exchange_<SHA256(compact identity JSON)>`. The visible message is the complete pretty JSON of that semantic object, retaining its declared identity, history and original bytes as text. The existing shared 1600-Unicode-codepoint chunker is used for stored message chunks; it is the same implementation re-exported by the host. The loss plan rejects a generated original above 16 MiB, over 8192 chunks per object or over 1000000 total chunks. No host guard is weakened. New native revision/source hashes bind the newly generated JSON/text; they do not replace original semantic hashes. Relationships, attachment payloads, embedding payloads and extensions outside each object are not materialized; notices report those omissions. The complete semantic bundle must be retained separately when those components matter. This is a text lowering, not restoration of native semantic IDs/history/graph/assets. Structured privacy, classification and access-policy metadata inside an object remains visible inert text; native policy enforcement is not reconstructed. Source selection/redaction remains a caller decision before lowering. Native database encryption remains the existing v1 implementation.

A generated candidate is not automatically adopted into the running Memory. Only existing Import78 performs preview, selection, conflict resolution, provenance, transactional publication and Undo. No alternate write path into an existing Memory is added. No product schema migration, app update or installer is part of this delivery.

## Standalone CLI

Build the `smem-convert` binary from package `schall-smem-convert`. Inputs/outputs shown below are placeholders; CLI output paths must be absolute and new. Passwords are supplied through an owner-only regular file (maximum 1024 bytes), never as argv values; trailing CR/LF is removed. Workspace requirements remain the native SDK contract.

```text
smem-convert validate json INPUT.json
smem-convert validate markdown INPUT.md
smem-convert validate json-document FOREIGN.json
smem-convert convert json INPUT.json markdown /ABS/NEW.md --new
smem-convert convert markdown INPUT.md json /ABS/NEW.json --new
smem-convert convert json-document FOREIGN.json json /ABS/NEW.json --new
smem-convert from-native SOURCE.smem PASSFILE WORKSPACE json /ABS/NEW.json --new
smem-convert from-native SOURCE.smem PASSFILE WORKSPACE markdown /ABS/NEW.md --new
smem-convert plan-native-text json INPUT.json
smem-convert to-native-text json INPUT.json MANIFEST.json PASSFILE WORKSPACE /ABS/NEW.smem --ack-loss
```

A manifest template must satisfy native manifest-1 validation and supply caller-reviewed local defaults for a fresh complete memory. It is a separate explicit input, never derived from imported semantic fields. The converter supplies new memory/snapshot IDs and zero external-original count; no source key or runtime authority is copied. Each successful command emits one JSON report: adapter/version, source-byte SHA-256, deterministic semantic model SHA-256, representational lossless flag, object/relation counts and component notices. Library lowering receives a Bundle rather than source bytes, so its source digest binds canonical model JSON; the CLI binds its actual input file. `lossless: true` on a semantic codec means the represented bundle was preserved, not that it contains all information from a native database or foreign application.

The supplied four-crate standalone workspace contains core/native/exchange/convert only and requires no Memory product, account, UI, model, network request or license server. Qualification and all commands in this project run exclusively on the Studio. It is a source SDK delivery, not an installed user application or a Python/TypeScript/Swift SDK release.
