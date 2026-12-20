"""Run the public fixed-label corpus with the independent validator, not the SDK."""
from pathlib import Path
import sys,json,hashlib
ROOT=Path(__file__).resolve().parents[1];V=ROOT/'integrations/open-smem/validator';sys.path.insert(0,str(V))
from smem_validator import validate
C=V/'corpus';cases=json.loads((C/'cases.json').read_text())['cases'];rows=[]
for case in cases:
 args={k+'_path':C/case[k]for k in ['source','request']if k in case}
 if 'source_profile'in case:args['source_profile']=case['source_profile']
 r=validate(case['profile'],C/case['input'],**args);ok=r['status']==case['expected_status']
 if 'expected_code'in case:ok=ok and case['expected_code']in [d['code']for d in r['diagnostics']]
 rows.append(dict(id=case['id'],profile=case['profile'],expected_status=case['expected_status'],actual_status=r['status'],diagnostics=r['diagnostics'],passed=ok))
 if not ok:print(json.dumps(rows[-1]));raise SystemExit(1)
assert len({r['id']for r in rows})==len(rows)
print(json.dumps(dict(format='smem.public-corpus-result/1',cases=len(rows),passed=sum(x['passed']for x in rows),corpus_manifest_sha256=hashlib.sha256((C/'cases.json').read_bytes()).hexdigest(),native_import=False,rows=rows)))
