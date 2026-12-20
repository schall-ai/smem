# Bounded format probes and ambiguity reports, v1

Recognition is an optional read-only step, separate from explicit validation,
conversion and Import78 adoption. It never selects a reader, calls registered
adapter methods, imports data, publishes output, decrypts a container or grants
host permissions. Existing explicit format commands and all native wire/catalog
contracts are unchanged. Report schema: `crates/smem-exchange/probe.schema.json`.

## API and fixed recognition scope

`smem-exchange::probe::inspect(Input, Limits)` accepts a byte prefix, total byte
length, optional extension and optional MIME hint. `Registry::probe` calls these
fixed built-in rules. It does not enumerate/call custom adapter descriptors,
readers or writers. Registering compiled adapters remains an explicit trusted
application action; imported metadata cannot register executable probes.

Recognized families are native SMEMV1, semantic JSON, semantic JSONL, the bound
Markdown carrier, generic JSON documents, physical JSON-line documents, bound
directory manifests and selected-Markdown-directory manifests. Unknown root
`smem.*`/`smem/` families are reported as `unknown-smem`, unsupported. Directory
manifests sampled as files still declare that a directory root is required.
No external memory format compatibility is inferred from filenames or resemblance.

Limits: at most 65536 supplied bytes; each syntax pass at most 4096 lexical nodes
and depth 16; at most 32 physical JSON lines; a partial root-header projection
at most 32 keys per header object and depth 16 (one nested JSONL header). A completely parsed JSON
value can identify late root profile keys without this prefix-key restriction.
Extensions are ASCII, at most 32 bytes; MIME hints ASCII, at most 128 bytes.
Recognition uses the caller's cancellation token and a cooperative deadline of
at most two seconds, checked between reads/scans. This is not OS-level preemption
of a blocking filesystem operation. No bytes after the sample are read by a probe.

Root claims are structural, not substring matches inside JSON strings or nested
ordinary fields. Reserved Markdown claims require an actual carrier heading or
comment delimiter. Native family signatures suppress text guesses; recognized
reserved profile families suppress automatic generic reinterpretation. Explicit
raw-document commands remain explicit choices and do not establish conformance
with a future profile. Probe reports are not accepted as import confirmations.

## Evidence and status

A candidate names the explicit format/workflow, required input kind, support
state, evidence strength and reason codes. Strengths are `hint`, `syntax`,
`claim` and `signature`, with no numerical confidence or probability claim.
`Supported` means the identified family/version has an implementation; it never
means the sampled source passed that implementation's full validation.

Extensions and MIME hints remain advisory. Each is compared separately against
content and against the other hint, so a matching MIME cannot conceal a wrong
extension. Conflicting hints are reported. Hint-only candidates cannot make a
source recognized, cannot resolve ambiguity and never select an adapter.
A single physical JSON value is genuinely ambiguous between JSON-document and
JSONL-document interpretations. Ordinary UTF-8 text without a content marker
stays unclassified even when its filename ends in `.md`.

Statuses:

* `unknown`: no confirmed built-in content evidence; hints may still be listed.
* `recognized`: one built-in content candidate, possibly only a prefix claim.
* `ambiguous`: multiple content candidates, including two root manifests.
* `incomplete`: prefix or syntax work budget is insufficient; not a corruption claim.
* `blocked`: unsafe input, inconsistent native framing or unconfirmed claimed syntax.
* `unsupported`: an observed reserved family/version/profile is not supported.

Every result has `selected_format: null`, `auto_import: false`,
`full_validation_performed: false`, `authentication_performed: false`, and action
`explicit_format_then_full_validation`. Even a complete sample is not a full
semantic validator: graph links, assets, carrier checksums, manifest inventories
and authentication are outside recognition. A valid-looking native header over
an all-zero ciphertext payload is deliberately recognized but not authenticated.

The report records sampled/total bytes, truncation and SHA-256 of the sampled
prefix. It is not a full-source checksum when truncated, a signature, an author
identity or a factual-verification result. No titles, content strings or raw
filesystem path are copied into evidence. A subsequent explicit reader reopens
and validates its source using its own current hash/confirmation rules.

## Filesystem wrapper

`smem-convert::probe::file` opens one regular single-link file with no-follow and
nonblocking flags. It samples at most 64 KiB in 4 KiB reads and compares length,
mtime/nanoseconds and link count before/after. Selected symlinks, hardlinks,
FIFOs, sockets, devices and directories are rejected. A native V1 signature is
checked with the unchanged core header parser and actual file length. There is
no passphrase request, KDF, payload read beyond the sample or database open.

`smem-convert::probe::directory` pins a no-follow root descriptor and tries only
`smem.directory.json` and `smem-markdown-manifest.json`, relative to that root.
Each manifest contributes at most 32 KiB, at most 64 KiB total. Missing manifests
are recorded as absent. Unsafe or unstable manifest objects block recognition;
inconclusive long prefixes are incomplete. There is no directory listing, child
inventory/asset access, symlink following, YAML/plugin interpretation or network
fetch. A malformed inventory can have a recognizable header, but full validation
still rejects it. A directory without these manifests stays unknown.

The directory digest covers the ordered tuples of the two fixed names, observed
lengths and prefix hashes (or absent/unreadable/unsafe states). It binds only this
manifest observation, not the contents or completeness of a directory tree.
The filesystem wrapper is qualified on macOS/Studio; no other OS/device claim.

## CLI and compatibility

```text
smem-convert probe-file INPUT [--media-type TYPE]
smem-convert probe-directory ROOT
```

These commands emit one JSON report and have no output-file, passphrase or
confirmation arguments. They cannot invoke a conversion. Existing `convert`,
`validate`, directory, native-full, native-text and edit/merge commands continue
to require their explicit formats and confirmations. `convert auto` is refused.
Only Import78 confirms/adopts/saves/undoes an existing Memory change. Native
container/header/crypto/manifest/catalog versions and existing S-Mem files remain
unchanged. External profile probes and public release remain separate work.
