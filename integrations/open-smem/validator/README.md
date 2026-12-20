# Independent fixed-profile SMEM validator

Python3.9+ standard library only. Runtime does not import the Rust SDK, use a DB,
resolve remote schemas, invoke subprocesses or fetch external references.
Use an explicit profile; `python3 -I smem-validate.pyz profiles` lists all eleven.
For portable files: `python3 -I smem-validate.pyz portable-file/1 INPUT.smemp`.
Contextual platform plans additionally require their exact source and request.

Exit0 valid,1 invalid,2 unsupported,3 limit/cancel/deadline,4 I/O rejection.
These are distinct from the normal Rust frontend exits. Reports contain fixed
codes/hashes/counts; action, authority, privacy and secret-safety flags stay false.
A correctly bound blocked plan may be profile-valid without permission to apply it.
The passive foreign profile checks integrity only, not complete foreign semantics.

Public synthetic corpus: corpus/cases.json (141 cases). Run tools/check_corpus.py
from the release workspace. Independently authored tests remain in tests/.
Build the optional zipapp using Python's standard-library zipapp tool. Independent
implementers may test on their own machines; the maintainer's qualification is
restricted to Studio. No runtime or dependencies are downloaded by the validator.
See the public handbook and SPECIFICATION.md for limits and normative constraints.
