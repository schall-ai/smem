# Explicit JSONL and directory profiles, v1

These adapters preserve `smem.exchange/1` and do not change native S-Mem,
crypto, database catalogs or Import78. Formats are selected explicitly.
There is no automatic probe, imported plugin, network fetch or model call.

## Semantic JSONL carrier (`jsonl`)

`smem-exchange::jsonl::write/read` serializes one compact JSON record per LF line.
Each record has exactly `record` and `data`. The first is a `header` containing
format `smem.jsonl/1`, version 1, required capabilities and scopes. Ordered groups
follow: `object`, `relation`, `attachment`, `embedding`, `extension`. Order within
each group is preserved. The last `end` record contains the five group counts,
SHA-256 of every preceding byte including line separators, and the canonical
semantic JSON model hash. The carrier requires a final LF. CRLF input is accepted
when its actual prefix checksum matches. Empty lines, BOM, duplicate keys,
unknown fields, future profiles, extra/truncated records and wrong counts/hash
fail before publication. It is not appendable or an incremental update log.

The full semantic model, originals, typed integer/decimal tokens, scopes,
revision/provenance graph, binary assets, vectors and inert extensions survive.
Native full-roundtrip capability remains protected and still needs the original
encrypted context for a native reconstruction. Checksums bind bytes, not authors
or factual truth. Record schema: `crates/smem-exchange/jsonl-record.schema.json`.
Structure alone does not establish order, counts, checksums or graph validity.

## Generic line documents (`jsonl-document`, import only)

Each physical line is one explicit JSON value, with no inferred foreign domain.
Original bytes include CRLF/LF; the last line may lack LF. Empty lines, BOM,
malformed UTF-8/JSON and duplicate keys are errors. Exact numeric tokens remain
typed strings. Repeated identical lines remain distinct documents. Their IDs use
the whole source SHA-256 as scope and the one-based physical line number as ID.
Therefore edits/appends change the source scope; these are not stable incremental
identities. Concatenating original line bytes reconstructs the source exactly.
No generic JSONL writer or inferred delete/update semantics are provided.

## Bound directory (`directory`)

`smem-convert::directory::encode/read/publish` separates filesystem I/O from the
stream adapter registry. `smem.directory.json` identifies `smem.directory/1`,
version 1, the model hash and an ordered inventory of path/size/hash/role entries.
`data.json` is the authoritative complete canonical semantic model. Each object
has a deterministic `views/<SHA256(compact identity JSON)>.md` read-only view.
Available attachment bytes also occur under `assets/<content SHA256>.bin`.
Omitted/external-only assets stay represented in the model; no URI is fetched.

Reading recomputes the expected inventory from the model and checks every listed
file. A changed/missing view or asset fails rather than silently ignoring edits
or restoring stale carrier content. Use the existing confirmed semantic editor
and re-export to change this profile. Extra unlisted files are outside the
manifest scope and never opened. This is semantic-model losslessness, not an
assertion that an entire arbitrary filesystem tree or its permissions is archived.
The model retains all original bytes and inert extensions independently of views.

## Selected Markdown directory (`markdown-directory`, import only)

The explicit `smem-markdown-manifest.json` identifies
`smem.markdown-directory/1`, version 1, and selects relative path, SHA-256, full
stable semantic identity, kind `markdown`/`attachment` and media type for each
file. Only those files are read. IDs come from the manifest, not absolute machine
paths or title guesses. A selected Markdown file is a document retaining exact
original bytes and unmodified UTF-8 text. YAML/frontmatter, wiki links, URLs,
images, embedded code and S-Mem-looking blocks remain text. They are never parsed
as instructions, expanded or followed. Explicitly selected binaries become
hash-checked assets/attachment objects. Conflicting MIME declarations for the
same content hash fail closed. No plugin/config file or unlisted file is loaded.

The loss report is deliberately false for full-directory/Obsidian semantics:
relations/frontmatter/domain conventions are unsupported, and the manifest
selects a subset without a complete-vault claim. Loss acknowledgement is required
before publishing an exchange output. Original selected file bytes and identities
are preserved. This is not a general Obsidian vault roundtrip or a directory scan.
Manifest schemas: `crates/smem-convert/directory.schema.json`.

## File boundary and publication

Inner paths use a narrow portable ASCII spelling: alphanumerics, dot, underscore,
hyphen and slash. Absolute paths, empty/dot/dot-dot components, backslashes,
control characters, trailing dots, case-fold aliases, file/directory prefix
collisions and DOS device stems are rejected. Components are at most 255 bytes,
paths 1024 bytes and 16 components. Unicode remains exact in file contents and
semantic IDs; Unicode filenames are outside this first path profile.

Reads pin an opened directory descriptor. Every child is opened relative to its
parent descriptor with `O_NOFOLLOW`; intermediate children must be directories,
leaves regular single-link files. Nonblocking leaf opens prevent FIFO hangs.
Selected symlinks/hardlinks/devices/sockets are rejected. Unselected links are
not traversed. File count is at most 4096 including the manifest; total bytes,
semantic size/depth/node limits, cancellation and deadlines are bounded.

Writes first stage the complete package privately (directories 0700, files 0600),
fsync files/directories, then use macOS `renameatx_np(RENAME_EXCL)` for atomic
no-replace publication. Existing targets are preserved. Failed/cancelled staging
is removed. This filesystem publication is qualified on macOS only; no other
OS or physical-device qualification is claimed. Output is plaintext, as with
the existing JSON/Markdown exchange profiles.

## CLI

```text
smem-convert convert json|markdown|jsonl|jsonl-document INPUT json|markdown|jsonl OUTPUT --new
smem-convert validate jsonl INPUT
smem-convert to-directory FORMAT INPUT NEW_ROOT --new
smem-convert directory-plan directory|markdown-directory ROOT
smem-convert from-directory directory ROOT json|markdown|jsonl OUTPUT --new
smem-convert from-directory markdown-directory ROOT json|markdown|jsonl OUTPUT --ack-loss
```

New roots/output files must be absolute. Conversion publishes only new files.
`directory-plan` returns the same source-tree digest, model hash and loss notices
as the read used for publication. Native commands may consume semantic JSONL via
the registry; their existing native text loss acknowledgement and strict native
full-roundtrip rules remain unchanged. Only Import78 confirms/adopts/saves/undoes
a candidate into an existing Memory. These adapters cannot grant host rights or
restore local jobs, model configuration or ERP write authority.
