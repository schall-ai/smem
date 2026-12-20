# Independent implementer pilot

The external-human pilot is pending. This is a ready-to-use protocol, not a result.
Use synthetic data and a new directory; no Schall account, app or native store is
required. Record your independent implementation and environment before starting.

1. Read SPECIFICATION.md and select exchange/1 plus portable/1 or one stream carrier.
2. Validate examples/hello.bundle.json using your reader; retain exact input hash.
3. Write the same model with your writer; preserve exact values, originals, IDs,
   revision references, vector bindings and inert optional bytes.
4. Check the result using the supplied normal CLI and independent validator.
5. Read a supplied CLI-produced carrier using your implementation. Report semantic
   agreement separately from byte-identical serialization. Retain all artifacts.
6. Run the public corpus with explicit expected statuses. Add a new synthetic
   interoperability case for every discrepancy; do not alter existing gold labels.
7. Verify unknown required features, malformed frames, duplicate keys and corrupted
   member bindings reject without native/app/network effects or destination overwrite.
8. Record deviations, unsupported optional semantics and resource limits. A failed
   or partial pilot remains visible. Do not copy production/private memories.

A report should include participant role (with consent), implementation/version,
selected profiles, OS/CPU/runtime, input/output SHA256, exact case IDs, pass/fail/
unsupported/limit counts, discrepancies and permission to publish the synthetic
artifacts. Human review, language review and certification are separate fields.
Use info@gofilemaker.de for a private initial issue report; no response SLA is
promised. Credentials, keys and private data must never accompany the report.
