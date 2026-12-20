"""Public profile registry and content-free result contract."""
from .base import *
from .exchange import decode_carrier,model_hash
from . import platform
from .single_file import decode as decode_single_file
from .containers import generated_directory,markdown_selection,foreign_integrity
PROFILES={
 'exchange-json/1':('exchange-core/1',['syntax','shape','integrity','references']),
 'exchange-jsonl/1':('exchange-core/1+jsonl/1',['syntax','shape','integrity','references','framing','model-digest']),
 'exchange-markdown/1':('exchange-core/1+markdown/1',['syntax','shape','integrity','references','bound-view']),
 'smem-directory/1':('directory/1',['syntax','shape','integrity','references','bound-views','selected-inventory']),
 'markdown-selection-integrity/1':('markdown-directory/1',['syntax','manifest-shape','selected-file-integrity','identity-uniqueness']),
 'platform-source/0':('platform-memory/0',['syntax','shape','integrity','references','ancestry-dag','representation-dag','output-bindings']),
 'platform-exchange/0':('platform-memory/0',['syntax','shape','integrity','references','ancestry-dag','representation-dag','output-bindings']),
 'platform-request/0':('platform-projection/0.1',['source-profile','request-shape','exact-source-selection']),
 'platform-plan/0':('platform-projection/0.1',['source-profile','request-shape','exact-source-selection','independent-plan-recomputation']),
 'portable-memory-integrity/1':('macpaw-1.0.0-1.1.0-f341f0703d73',['closed-inventory','checksums','file-hashes','record-object-framing','counts']),
 'portable-file/1':('portable-file/1+directory/1+exchange-core/1',['framing','commit-digest','closed-inventory','member-hashes','directory-bindings','syntax','shape','integrity','references']),
}
FALSE=['native_import','native_mapping','writes','execution','authentication','source_authority','lifecycle_applied','privacy_closure_verified','secret_safety_verified','acknowledgement_override']
def describe():return dict(format='smem.validator-profiles/1',implementation='smem-validator-python/1',profiles=[dict(id=k,specification=v[0],checks=v[1])for k,v in PROFILES.items()],database_backend=False,reference_sdk_called=False,native_import=False,conformance_awarded=None)
def validate(profile,path,limits=None,cancel=None,source_path=None,source_profile=None,request_path=None):
 b=Budget(limits,cancel);report=dict(format='smem.validation/1',implementation='smem-validator-python/1',profile=profile if profile in PROFILES else None,specification=PROFILES[profile][0]if profile in PROFILES else None,status='invalid',profile_valid=False,source_sha256=None,model_sha256=None,checks_completed=[],counts={},diagnostics=[],optional_extension_semantics_checked=False,reference_sdk_called=False,database_backend=False,signature_trust_checked=False,conformance_awarded=None,**{k:False for k in FALSE});root=None
 try:
  require(profile in PROFILES,'PROFILE_UNSUPPORTED','unsupported');b.check();bundle=None
  if profile in ['smem-directory/1','markdown-selection-integrity/1','portable-memory-integrity/1']:
   root=Directory(path,b)
   if profile=='smem-directory/1':bundle=generated_directory(root,b)
   elif profile=='markdown-selection-integrity/1':report['counts']['selected_files']=markdown_selection(root,b)
   else:report['counts']['framed_records']=foreign_integrity(root,b)
   report['source_sha256']=H(wire({k:H(v)for k,v in sorted(root.cache.items())}));report['counts']['read_files']=len(root.cache)
  else:
   data=file_bytes(path,b);report['source_sha256']=H(data);require(not data.startswith(b'SMEMV1'),'NATIVE_PROFILE_UNSUPPORTED','unsupported')
   if profile=='portable-file/1':bundle,count=decode_single_file(data,b);report['counts']['container_members']=count
   elif profile.startswith('exchange-'):bundle=decode_carrier(profile,data,b)
   elif profile in ['platform-source/0','platform-exchange/0']:
    s,_=platform.source(profile,data,b);bundle=s['bundle'];report['model_sha256']=H(wire(s));report['counts']['representations']=len(s['profile']['representations'])
   else:
    require(source_path is not None and source_profile in ['platform-source/0','platform-exchange/0'],'SOURCE_CONTEXT_REQUIRED','unsupported');source_data=file_bytes(source_path,b);s,origin=platform.source(source_profile,source_data,b)
    if profile=='platform-request/0':r=platform.request(data,s,b)
    else:
     require(request_path is not None,'REQUEST_CONTEXT_REQUIRED','unsupported');request_data=file_bytes(request_path,b);r=platform.request(request_data,s,b);actual=parse(data,b);require(type(actual)is dict and type(actual.get('origin'))is dict,'PLAN_SHAPE');require(actual['origin'].get('kind')=='file','PLAN_ORIGIN_UNSUPPORTED','unsupported');expected=platform.project(s,origin,r,request_data,b)
     # Token metadata may only represent integer tokens; compare their exact wire
     # shape through a strict structural projection, not Python string/int equality.
     require(_equal(_numeric(actual),expected),'PLAN_BINDING');report['validated_artifact_status']=expected['status']
    report['model_sha256']=H(wire(s));report['counts']['selected_revisions']=len(r['select'])
  if bundle is not None:
   if report['model_sha256']is None:report['model_sha256']=model_hash(bundle)
   report['counts'].update(objects=len(bundle['objects']),relations=len(bundle['relations']),attachments=len(bundle['attachments']),embeddings=len(bundle['embeddings']),inert_extensions=len(bundle['extensions']))
  b.check();report.update(status='valid',profile_valid=True,checks_completed=PROFILES[profile][1])
 except Failure as e:report.update(status=e.status,diagnostics=[dict(code=e.code)])
 except UnicodeError:report.update(status='invalid',diagnostics=[dict(code='UNICODE_SCALAR')])
 except OSError:report.update(status='io_error',diagnostics=[dict(code='IO_REJECTED')])
 except (ValueError,TypeError,KeyError,IndexError,RecursionError,OverflowError):report.update(status='invalid',diagnostics=[dict(code='FIELD_SHAPE')])
 finally:
  if root is not None:root.close()
 report['limits']={k:getattr(b.l,k)for k in ['input_bytes','decoded_bytes','nodes','records','references','files','depth','seconds']};return report

def _numeric(v):
 if type(v)is Token:return uint(v)
 if type(v)is dict:return {k:_numeric(x)for k,x in v.items()}
 if type(v)is list:return [_numeric(x)for x in v]
 return v
EXIT={'valid':0,'invalid':1,'unsupported':2,'limit':3,'io_error':4}

def _equal(a,b):
 if type(a)is not type(b):return False
 if type(a)is dict:return a.keys()==b.keys()and all(_equal(a[k],b[k])for k in a)
 if type(a)is list:return len(a)==len(b)and all(_equal(x,y)for x,y in zip(a,b))
 return a==b
