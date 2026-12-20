# S-Mem semantic exchange profile 1

Status: implementation candidate, 28 November 2026. Normative terms MUST, MUST NOT and MAY apply to this profile. This is a separate logical interchange profile, not a change to native SMEMV1, envelope 1, cryptography 1, manifest 1 or database schema 37. It is not a published external standard. The executable shape is [semantic-exchange-v1.schema.json](semantic-exchange-v1.schema.json); cross-record validation below is additionally required.

## Wire format and capabilities

A bundle is one UTF-8 JSON object with `format: "smem.exchange/1"`, integer-token `version: 1`, `required`, `scopes`, `objects`, `relations`, `attachments`, `embeddings`, and `extensions`. Duplicate JSON keys, including escaped aliases, trailing input, invalid Unicode escapes, non-JSON numbers and unknown structural properties MUST be rejected. A BOM is not part of this profile. Writers emit all fields, nullable fields as null, tagged values, deterministic struct order, lexicographically sorted value maps, pretty JSON and one final LF. This writer encoding is the `model_sha256` encoding; it is not a claim of JSON Canonicalization Scheme conformance. List order is significant and MUST be preserved.

Required capabilities MUST be unique and known. `identity/1` and `content/1` are mandatory. Optional supported capabilities are `history/1`, `provenance/1`, `graph/1`, `attachments/1`, `embeddings/1`, `extensions/1`. An unknown required capability or required extension MUST fail closed. Known fields remain valid when an optional capability is not listed as required; the required list declares minimum reader competence, not data deletion permission.

## Identity, scope, objects and history

An identity is the exact `(namespace, scope, id)` string tuple. Components MUST be nonempty, free of Unicode control characters and at most 1024 UTF-8 bytes. No case folding, URL resolution or Unicode normalization is allowed. Uniqueness is scoped to the whole tuple, not `id` alone. Object and relationship identities occupy separate sets.

A scope declares `namespace`, `scope`, `complete`, and `deletion_semantics`. Namespace/scope pairs MUST be unique. Each object MUST belong to a declared scope. `complete` describes the producer's claim about its selected content domain; it grants no authority. In this version `deletion_semantics` MUST be false. Missing objects or historical revisions MUST NOT imply deletion, replacement or synchronization.

An object has `id`, `kind`, `title`, `current`, nonempty `revisions`, a typed `fields` map and attachment SHA-256 references. Supported kinds are conversation, message, memory, document, attachment, project, task, person, organization, entity and event. These classify data; they do not create tasks, identities, business records or host permissions. Kind-specific business schemas are not defined by this first profile.

Each revision has a unique nonempty opaque `id`, optional `original`, optional `text`, optional `data`, `times` and `provenance`. `current` MUST identify exactly one retained revision. Revision identifiers are not presumed to be hashes. `original` contains the original media type, lowercase SHA-256 of exact original bytes, and canonical padded RFC 4648 base64. Original bytes MUST NOT be normalized or replaced by a reserialized semantic value. The raw hash and the bundle's `model_sha256` have distinct purposes and MUST NOT be substituted for one another.

## Exact values and time

`Value` uses `{ "type": ..., "value": ... }`. Canonical null contains only `type`; readers also accept an explicit `value: null`. Structural numeric metadata (version, sizes, dimensions) MUST use integer tokens without a fraction or exponent; semantic numbers use the string payloads below. Values are null, bool, integer, decimal, float64, text, binary, array and object. Integer and decimal payloads are strings with JSON number grammar; integers have no decimal point/exponent. This preserves values beyond 64-bit and JavaScript precision, exponent spelling, trailing decimal zeroes and negative zero. `float64` is exactly 16 lowercase hexadecimal digits encoding finite IEEE-754 binary64 bits, most significant digit first. Binary payloads are canonical padded base64. Empty string, absent optional field, null, empty array and empty map remain distinct.

Time entries contain an exact typed `value` and unit label `unix_seconds`, `iso8601` or `source`. This version preserves declared source values without calendar normalization, timezone conversion or ordering. Unit labels are not proof of a valid date; consumers MUST validate their application-level time requirements before comparison. No last-writer-wins merge is defined.

## Provenance and graph

Evidence contains source identity, optional revision, inert locator and `unresolved`. A resolved reference MUST identify a retained object and, if specified, a retained revision. An unresolved reference is retained as evidence of incompleteness; it MUST NOT create an object, fetch a URL or assert verified truth.

A relation contains a unique identity, `from`, `to`, a nonempty predicate, typed `data`, evidence and `unresolved`. Resolved endpoints MUST exist. Unresolved relations MAY retain absent endpoints. Data, classifications and source claims MUST remain source claims. Graph extraction from native files uses complete retained current entity payloads, never the product's bounded graph display.

## Assets, embeddings and opaque extensions

An attachment is identified by lowercase SHA-256 and declares media type and byte length. Present base64 data MUST match both. `omitted` MUST equal the absence of embedded data. An optional `external` string is inert metadata, never a filesystem path or network instruction to follow. Object attachment references MUST resolve to attachment records. This profile does not unpack archives or write asset paths.

An embedding declares subject, revision, segment, model, model digest, preprocessing description, dimension, encoding and base64. The subject/revision MUST exist. Encoding is `f32le`, dimension is 1–65536 and byte length exactly four times dimension; every component MUST be finite. Duplicate subject/revision/segment/model/digest/preprocessing combinations are rejected. Stored vectors do not establish model compatibility, preprocessing completeness, trust or a right to run inference. A native producer labels unspecified preprocessing explicitly; consumers MUST NOT automatically activate those vectors.

Extensions have a unique nonempty namespace, `required: false`, and hash-checked opaque raw data. Unknown optional bytes MUST survive a supported semantic roundtrip unchanged. They MUST NOT become SQL, code, credentials, configuration, jobs, tool grants, instructions or model context.

## Limits and failure

Default adapter limits: 64 MiB input/output, 64 MiB cumulative decoded semantic content, 8 MiB individual semantic string, 100000 objects/scopes/assets/vectors/extensions, 200000 relations, 100000 revisions per object, 1000000 value/revision/evidence/reference nodes, typed value depth 32 and 120 seconds per processing phase. The JSON envelope parser additionally permits tagged structural depth up to 96; the typed value validator still enforces 32. Base64 overhead and repeated original/text representations count toward limits. Implementations MAY choose smaller limits and MUST report rejection, never truncate silently. Reference validation uses indexed revision identities. Cancellation is cooperative at bounded processing boundaries; blocking caller-provided readers must provide their own I/O deadline. Native SDK phases retain their own resource/deadline contract.

Writers MUST fully validate before publishing. CLI JSON/Markdown output is a new owner-only file, atomically linked from private staging, without replacing an existing path. Cancellation before publication MUST leave no target. Imported data is inert. These JSON/Markdown files are plaintext exports; they do not inherit native encryption. No signature, authenticity of facts, deletion ledger, field merge or incremental synchronization conformance is claimed.
