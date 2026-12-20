# SMEM 0.1.0-preview.1

Open, provider-independent memory interchange for applications and AI systems.
This developer preview freezes the existing exchange/1 and portable/1 profiles.
The portable file is plaintext. Native encrypted .smem files keep their separate
unchanged formats and Import78 compatibility contract.

[Documentation](https://schall-ai.github.io/smem/) · [Deutsch](https://schall-ai.github.io/smem/docs/de/index.html) ·
[Specification](SPECIFICATION.md) · [Release provenance](PUBLICATION.md)

## Start

The release includes smem-tools, two Rust SDK crates, the independent Python
validator, public conformance cases, a fresh consumer and the ten-language handbook.
See docs/index.html in the built documentation package, or docs-source/en.md
in a source checkout. English is authoritative for normative profile definitions.

```sh
smem-tools --help
smem-tools validate json examples/hello.bundle.json
smem-tools pack json examples/hello.bundle.json example.smemp --new
smem-tools check example.smemp
smem-tools unpack example.smemp json restored.json --new
python3 smem-validate.pyz portable-file/1 example.smemp
```

Each output must be new and its parent directory must exist. Never retry an exit3
without checking whether publication already happened. Keep native backups separately.

## Source build

Use Rust1.89 or newer. The distribution is one independent Cargo workspace.
The maintainer qualification is executed exclusively on Studio. Independent
implementers may build and test on their own systems; the format requires no
Schall machine or account. The ordinary source commands are:

```sh
cargo build --release --locked --offline -j2 --workspace
cargo test --locked --offline -j2 --workspace
```

Offline builds require the pinned dependency sources to be present already.
A source checkout does not contain a compiler or Cargo registry cache.
CLI validation does not require Python. The separate validator requires Python3.9+.
Initial binary qualification is macOS ARM64 and x86_64 under Rosetta. Other targets
are not qualified by this preview. No account, application license, model, database,
network service or Schall AI Memory instance is needed for portable exchange.

## Scope

Generic exchange JSON, bound Markdown, JSONL and indexed portable snapshots are
supported. Optional profile0 planning and passive foreign integrity checks expose
limited claims. Application imports, FileMaker integration, live providers, native
store editing, distributed synchronization and trusted deletion are separate work.
Examples are synthetic. Hashes prove byte agreement, not truth or source authority.

## Licenses

Project-authored code and schemas: Apache-2.0. Handbook/specification text: CC-BY-4.0.
Project-authored synthetic examples and fixtures: CC0-1.0. Third-party license texts
and components retain their original terms. See LICENSING.md and THIRD_PARTY.md.
This explicit public source subset does not relicense the commercial application.
See publication.json for live publication status, qualification.json for the
Studio evidence and PUBLICATION.md for the unchanged downloadable snapshots.
