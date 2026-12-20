# SMEM portable profiles — normative release index

Edition 0.1.0-preview.1 freezes the existing wire contracts; it introduces no new
native container or encryption version. English normative MUST, MUST NOT and MAY
have their ordinary requirement meanings. The complete contract combines the
linked shape schemas, prose constraints and cross-record integrity rules.
Schema-only validation cannot replace the latter. The reference source and an
independently implemented validator are supplied; neither defines user authority.

## Normative documents

* [Logical exchange and exact values](docs/spec/semantic-exchange-v1.md)
* [Exchange shape](docs/spec/semantic-exchange-v1.schema.json)
* [JSON and bound Markdown](docs/spec/json-markdown-adapters-v1.md)
* [JSONL and generated directory](docs/spec/jsonl-directory-adapters-v1.md)
* [Single-file frame, member inventory and hash domains](docs/spec/portable-single-file-v1.md)
* [Machine-readable frame layout](docs/spec/portable-single-file-v1.layout.json)
* [Platform Memory source and inert projection plan](docs/spec/platform-memory-projection-v0.md)
* [Platform shape](crates/smem-exchange/platform.schema.json)
* [Independent validator contract](docs/spec/independent-validator-v1.md)
* [SDK API scope](docs/spec/portable-sdk-v1.md)

The dated implementation-candidate status and earlier command examples in the
frozen technical documents record their original introduction. This release's
normal end-user program is **smem-tools**; its six explicit operations are listed
in the handbook. Historical smem-portable command examples refer to the SDK's
separate development frontend. They do not add normal CLI features or a native
import route. Historical qualification references are not inherited release claims.
Current release evidence is qualification.json. Exact historical validator pins
are also provided at their original relative source paths; no runtime remote
schema lookup occurs.

## Profile registry and compatibility

The core identifiers are smem.exchange/1, smem.directory/1 and smem.portable/1.
Native SMEMV1, envelope1, crypto1, manifest1 and Import78 remain separate and
unchanged. Native source schema support21–37 is not widened to Host41.
The portable toolkit has no native read/write/apply feature.

A required unknown capability MUST reject dependent processing. Optional unknown
extension bytes MAY be retained only as hash-bound inert data. No metadata can
supply code, a database query, credentials, a schema resolver, an automatic network
request, model context or a host permission. Scope completeness MUST NOT authorize
deletion. Model identity, exact values, list order and original byte hashes MUST
survive supported roundtrips. Any unsupported or lossy projection MUST be reported
explicitly before a separate application decides whether it can proceed.

## Changes and error handling

Software releases and wire versions are independent. Changing a normative wire
rule requires a new compatible profile or explicit new version, with migration
and negative examples. Published definitions stay available with dated errata.
Unknown versions are not guessed. Invalid owned formats are not downgraded to
plain documents. Limits reject; they never silently truncate a valid model.

Hashes establish byte agreement, not truth, signatures, source authority, privacy,
secret safety, deletion finality or application adoption. Portable carriers are
plaintext. File publication may be uncertain after a failure; readback and an
explicit recovery decision are required. No forced ACK changes a technical block.

## Implementer conformance procedure

Implement the selected contract without Schall software. Use the public corpus
and preserve its case identifiers and expected status/code. Verify both positive
and negative cases; unsupported and limit are distinct outcomes. Then exchange a
complete example in both directions with another implementation and retain input,
output, version and hash evidence. The supplied independent Python validator may
be used as one check, not as the only oracle for your own business semantics.

Claims must name exact profiles, versions and test environment. A core check does
not award optional-profile, native, authenticity or lifecycle conformance. This
preview does not operate a certification authority. External human pilot evidence
is currently pending and is not substituted with internal CPU repetitions.
