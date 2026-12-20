# Public release provenance

This repository publishes the isolated SMEM 0.1.0-preview.1 portable developer
preview. It contains no private application repository or its history. The exact
Studio-qualified original subset is recorded in provenance/qualified-source-map.json;
provenance/effective-compiler-inputs.json identifies the unchanged compiler inputs.
Publication changes are limited to repository metadata, links, license inventories
and static deployment configuration. Rust/Python SDK/validator code and Cargo lock
remain unchanged. Existing SMEM and Import78 contracts are not widened.

The three downloadable release ZIPs are the unchanged qualified originals. Their
local-candidate metadata and operation-level false authority/conformance flags
remain intact. They are historical qualification snapshots, not declarations of
the live repository's visibility. publication.json records actual online publication;
qualification.json records the completed Studio qualification. A public release
never grants source authority, secret safety, native adoption or trust.

The documentation is already rendered. The optional GitHub Pages workflow only
checks out, packages and deploys these prebuilt static files. It contains no Cargo,
Python renderer, tests or other software build. All maintainer builds and tests
remain exclusively on Studio. There is no automatic cloud test workflow.

Binaries are raw developer builds, without public Developer-ID/notarization
qualification. Source is provided. External human implementer pilot and human
translation review remain open; the release is explicitly a prerelease.
