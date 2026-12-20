"""Independent Platform Memory v0 model and source-bound plan verification."""
import graphlib
from .exchange import *
NS='schall.platform-memory/0'
KIND_MAP={k:('entity'if k in ['system_object','layout_object']else'event'if k in ['issue','test_result']else'document')for k in ['system_object','data_structure','layout','layout_object','function_container','dependency','requirement','decision','issue','experiment','test_result','historical_context']}
REP_KINDS={'original','relational','graph','vector','training_dataset','history'}
SAFETY={k:False for k in ['native_import','native_mapping','writes','projection_executed','platform_execution','model_calls','lifecycle_applied','authentication','source_authority','loss_ack_override','privacy_closure_verified','secret_safety_verified']};SAFETY['conformance_awarded']=None
STATE=['current','historical','stale','unresolved','not_materialized','unsupported']
def ordered(v,fields):return {k:v.get(k)for k in fields}
def refkey(v):return (identity(v['object']),v['revision'],v['external'])
def norm_ref(v,objects,b,external=False):
 shape(v,['object','revision','external']);key=identity(v['object']);text(v['revision'],id=True);boolean(v['external']);b.ref();require((external and v['external'])or(not v['external']and key in objects and v['revision']in objects[key]),'PLATFORM_REFERENCE');return dict(object=norm_id(v['object']),revision=v['revision'],external=v['external'])
def topo(parents,b):
 for name,values in parents.items():
  b.node(len(values));require(len(set(values))==len(values)and all(v in parents for v in values),'DAG_PARENT')
 try:return list(graphlib.TopologicalSorter(parents).static_order())
 except graphlib.CycleError:raise Failure('DAG_CYCLE')
def validate_profile(v,bundle,b):
 fields=['format','version','platform_id','adapter_id','adapter_version','records','dependencies','representations'];shape(v,fields);require(v['format']=='smem.platform-memory/0'and uint(v['version'])==0,'PLATFORM_VERSION','unsupported')
 for k in fields[2:5]:text(v[k],id=True)
 objects={identity(o['id']):o for o in bundle['objects']};revisions={key:{r['id']:r for r in o['revisions']}for key,o in objects.items()};require(bundle['objects']and len(v['records'])==len(objects),'PLATFORM_COVERAGE');require(not any(e['namespace']==NS for e in bundle['extensions']),'PLATFORM_RESERVED_NAMESPACE');records=[];record_index={}
 for r in array(v['records'],b):
  shape(r,['object','kind','ancestry','test_claims']);key=identity(r['object']);require(key in objects and key not in record_index and r['kind']in KIND_MAP and objects[key]['kind']==KIND_MAP[r['kind']],'PLATFORM_KIND_BINDING');ancestry=[];parents={}
  for a in array(r['ancestry'],b):
   shape(a,['revision','parents']);text(a['revision']);require(a['revision']not in parents,'REVISION_PARENT_COLLISION');p=array(a['parents'],b,b.l.nodes)
   for x in p:text(x)
   parents[a['revision']]=p;ancestry.append(dict(revision=a['revision'],parents=p))
  require(set(parents)==set(revisions[key]),'ANCESTRY_COVERAGE');topo(parents,b);claims=[];seen=set()
  for t in array(r['test_claims'],b,b.l.nodes):
   hashes=['suite_sha256','code_sha256','input_sha256','evidence_sha256'];shape(t,['revision','status','method'],hashes);require(r['kind']=='test_result'and t['revision']in revisions[key]and t['revision']not in seen,'TEST_CLAIM');seen.add(t['revision']);require(t['status']in ['not_run','passed','failed','error','unsupported']and t['method']in ['static','simulated','executed'],'TEST_METHOD')
   for k in hashes:
    if t.get(k)is not None:digest(t[k])
   require(t['status']=='not_run'or all(t.get(k)is not None for k in hashes),'TEST_BINDINGS');claims.append(ordered(t,['revision','status','method']+hashes))
  require((r['kind']=='test_result'and seen==set(revisions[key]))or(r['kind']!='test_result'and not claims),'TEST_COVERAGE');nr=dict(object=norm_id(r['object']),kind=r['kind'],ancestry=ancestry,test_claims=claims);records.append(nr);record_index[key]=nr
 deps=[];seen=set();targets={'uses_definition':'function_container','uses_schema':'data_structure','implements_requirement':'requirement','checks_experiment':'experiment','records_decision':'decision','observes_issue':'issue'}
 for d in array(v['dependencies'],b,b.l.references):
  shape(d,['id','from','to','kind','required']);text(d['id'],id=True);require(d['id']not in seen,'DEPENDENCY_COLLISION');seen.add(d['id']);fr=norm_ref(d['from'],revisions,b);to=norm_ref(d['to'],revisions,b,True);boolean(d['required']);require(d['kind']in set(targets)|{'derives_from','context_member'},'DEPENDENCY_KIND')
  if not to['external']:
   fk=record_index[identity(fr['object'])]['kind'];tk=record_index[identity(to['object'])]['kind'];require(d['kind']not in targets or tk==targets[d['kind']],'DEPENDENCY_TARGET_KIND');require(d['kind']!='uses_definition'or fk in ['layout','layout_object'],'DEPENDENCY_SOURCE_KIND');require(d['kind']!='checks_experiment'or fk=='test_result','DEPENDENCY_SOURCE_KIND')
  deps.append(dict(id=d['id'],**{'from':fr},to=to,kind=d['kind'],required=d['required']))
 reps=[];rep_index={};relations={identity(r['id']):r for r in bundle['relations']};assets={a['sha256']:a for a in bundle['attachments']};vectors={(identity(e['subject']),*(e[k]for k in ['revision','segment','model','model_digest','preprocessing']))for e in bundle['embeddings']}
 for r in array(v['representations'],b):
  fields=['id','owner','kind','sources','depends_on','transformation','output'];shape(r,[k for k in fields if k!='transformation'],['transformation']);text(r['id'],id=True);require(r['id']not in rep_index and r['kind']in REP_KINDS,'REPRESENTATION_KIND');owner=norm_ref(r['owner'],revisions,b);sources=[norm_ref(s,revisions,b,True)for s in array(r['sources'],b,b.l.references)];require(sources and len({(identity(s['object']),s['revision'])for s in sources})==len(sources),'REPRESENTATION_SOURCES');parents=array(r['depends_on'],b,b.l.nodes)
  for p in parents:text(p)
  t=r.get('transformation')
  if t is not None:shape(t,['id','version','parameters_sha256']);text(t['id'],id=True);text(t['version'],id=True);digest(t['parameters_sha256']);t=ordered(t,['id','version','parameters_sha256'])
  require(r['kind']=='original'or t is not None,'TRANSFORMATION_REQUIRED')
  if r['kind']=='original':require(sources==[owner]and not parents and t is None,'ORIGINAL_LINEAGE')
  out=r['output'];require(type(out)is dict and type(out.get('kind'))is str,'OUTPUT_SHAPE');k=out['kind'];keys={refkey(s)for s in sources}
  if k in ['original','record']:
   shape(out,['kind','source']);s=norm_ref(out['source'],revisions,b);require(refkey(s)in keys and r['kind']==('original'if k=='original'else'relational'),'OUTPUT_LINEAGE')
   if k=='original':require(s==owner and revisions[identity(s['object'])][s['revision']]['original']is not None,'ORIGINAL_MISSING')
   output=dict(kind=k,source=s)
  elif k=='graph':
   shape(out,['kind','relations']);require(r['kind']=='graph'and out['relations'],'OUTPUT_KIND');relids=[identity(i)for i in array(out['relations'],b,b.l.references)];require(len(set(relids))==len(relids)and all(i in relations for i in relids),'GRAPH_REFERENCE');source_map={}
   for s in sources:source_map.setdefault(identity(s['object']),set()).add(s['revision'])
   for i in relids:
    edge=relations[i];require(identity(edge['from'])in source_map and identity(edge['to'])in source_map,'GRAPH_LINEAGE')
    for e in edge['evidence']:require(identity(e['source'])in source_map and(e['revision']is None or e['revision']in source_map[identity(e['source'])]),'GRAPH_LINEAGE')
   output=dict(kind=k,relations=[norm_id(i)for i in out['relations']])
  elif k=='vector':
   shape(out,['kind','key']);vkey=out['key'];fields=['subject','revision','segment','model','model_digest','preprocessing'];shape(vkey,fields)
   for name in fields[1:]:text(vkey[name],id=True)
   key=(identity(vkey['subject']),*(vkey[name]for name in fields[1:]));require(r['kind']=='vector'and key in vectors and(key[0],key[1],False)in keys,'VECTOR_LINEAGE');output=dict(kind=k,key={name:(norm_id(vkey[name])if name=='subject'else vkey[name])for name in fields})
  elif k=='training_dataset':shape(out,['kind','sha256']);digest(out['sha256']);require(r['kind']==k and out['sha256']in assets,'DATASET_REFERENCE');output=ordered(out,['kind','sha256'])
  elif k=='history':
   shape(out,['kind','revisions']);refs=[norm_ref(s,revisions,b)for s in array(out['revisions'],b)];require(r['kind']==k and refs and len({refkey(s)for s in refs})==len(refs)and all(refkey(s)in keys for s in refs),'HISTORY_LINEAGE');output=dict(kind=k,revisions=refs)
  else:shape(out,['kind','reason']);require(k=='unavailable'and out['reason']in ['not_materialized','unsupported'],'OUTPUT_KIND');output=ordered(out,['kind','reason'])
  nr=dict(id=r['id'],owner=owner,kind=r['kind'],sources=sources,depends_on=parents,transformation=t,output=output);reps.append(nr);rep_index[r['id']]=nr
 topo({r['id']:r['depends_on']for r in reps},b);return dict(format='smem.platform-memory/0',version=0,platform_id=v['platform_id'],adapter_id=v['adapter_id'],adapter_version=v['adapter_version'],records=records,dependencies=deps,representations=reps)
def source(profile,data,b):
 if profile=='platform-source/0':
  v=parse(data,b);shape(v,['format','version','bundle','profile']);require(v['format']=='smem.platform-source/0'and uint(v['version'])==0,'PLATFORM_SOURCE_VERSION','unsupported');bundle=validate_bundle(v['bundle'],b);p=v['profile'];fmt='source-json'
 else:
  bundle=decode_carrier('exchange-json/1',data,b);found=[i for i,e in enumerate(bundle['extensions'])if e['namespace']==NS];require(len(found)==1,'PLATFORM_EXTENSION_REQUIRED');e=bundle['extensions'].pop(found[0]);require(e['raw']['media_type']=='application/json','PLATFORM_EXTENSION_TYPE');p=parse(binary(e['raw']['base64'],b),b);fmt='exchange-json'
 p=validate_profile(p,bundle,b);s=dict(format='smem.platform-source/0',version=0,bundle=bundle,profile=p);return s,dict(kind='file',format=fmt,sha256=H(data))
def request(data,s,b):
 r=parse(data,b);shape(r,['format','version','target','select','history','representations']);require(r['format']=='smem.platform-projection-request/0'and uint(r['version'])==0,'REQUEST_VERSION','unsupported');require(r['target']in ['semantic_carrier','text_view']and r['history']in ['selected','ancestors','all_retained'],'REQUEST_MODE');revisions={identity(o['id']):{v['id']:v for v in o['revisions']}for o in s['bundle']['objects']};refs=[norm_ref(v,revisions,b)for v in array(r['select'],b)];require(refs and len({refkey(v)for v in refs})==len(refs),'REQUEST_SELECTION');reps=array(r['representations'],b)
 for v in reps:text(v,id=True)
 require(len(set(reps))==len(reps)and set(reps)<={p['id']for p in s['profile']['representations']},'REQUEST_REPRESENTATIONS');return dict(format=r['format'],version=0,target=r['target'],select=refs,history=r['history'],representations=reps)
def project(s,origin,r,request_data,b):
 bundle=s['bundle'];p=s['profile'];objects={identity(o['id']):o for o in bundle['objects']};rev={(key,v['id'],False):v for key,o in objects.items()for v in o['revisions']};explicit={refkey(v)for v in r['select']};chosen=set(explicit);parent={(identity(o['object']),a['revision'],False):a['parents']for o in p['records']for a in o['ancestry']}
 if r['history']=='all_retained':chosen={key for key in rev if key[0]in {c[0]for c in explicit}}
 if r['history']=='ancestors':
  pending=list(chosen)
  while pending:
   b.check();v=pending.pop()
   for ancestor in parent[v]:
    key=(v[0],ancestor,False)
    if key not in chosen:chosen.add(key);pending.append(key)
 require(len(chosen)<=b.l.records,'SELECTION_LIMIT','limit')
 def ref_dict(k):return dict(object=dict(zip(['namespace','scope','id'],k[0])),revision=k[1],external=k[2])
 def fp(v):return H(wire(v))
 findings=[]
 def finding(code,sha,blocking=False):require(len(findings)<4096,'FINDING_LIMIT','limit');findings.append(dict(code=code,subject_sha256=sha,blocking=blocking))
 dependencies=[]
 for d in p['dependencies']:
  b.check()
  if refkey(d['from'])not in chosen:continue
  state='external'if d['to']['external']else'included'if refkey(d['to'])in chosen else'outside_selection';sha=fp(d['id'])
  if state!='included':finding(('required'if d['required']else'optional')+'_dependency_'+('external'if state=='external'else'outside_selection'),sha,d['required'])
  dependencies.append(dict(id_sha256=sha,required=d['required'],resolution=state))
 reps={v['id']:v for v in p['representations']};states={};assets={a['sha256']:a for a in bundle['attachments']};relations={identity(e['id']):e for e in bundle['relations']}
 for name in topo({k:v['depends_on']for k,v in reps.items()},b):
  rep=reps[name];level=0 if objects[identity(rep['owner']['object'])]['current']==rep['owner']['revision']else 1
  for src in rep['sources']:
   other=3 if src['external']else(1 if rep['kind']in ['original','history']else 2)if objects[identity(src['object'])]['current']!=src['revision']else 0;level=max(level,other)
  for par in rep['depends_on']:other=states[par];level=max(level,2 if other==1 and rep['kind']not in ['original','history']else other)
  out=rep['output']
  if out['kind']=='training_dataset'and assets[out['sha256']]['data']is None:level=max(level,4)
  if out['kind']=='graph'and any(relations[identity(i)]['unresolved']or any(e['unresolved']for e in relations[identity(i)]['evidence'])for i in out['relations']):level=max(level,3)
  if out['kind']=='unavailable':level=max(level,4 if out['reason']=='not_materialized'else 5)
  states[name]=level
 representations=[];selected_reps=set(r['representations'])
 for name in r['representations']:
  rep=reps[name];sha=fp(name)
  if refkey(rep['owner'])not in chosen:finding('representation_owner_outside_selection',sha,True)
  for src in rep['sources']:
   if src['external']:finding('representation_source_external',sha,True)
   elif refkey(src)not in chosen:finding('representation_source_outside_selection',sha,True)
  for dep in rep['depends_on']:
   if dep not in selected_reps:finding('representation_parent_outside_selection',sha,True)
  state=STATE[states[name]]
  if state!='current':finding('representation_'+state,sha,state in ['unresolved','not_materialized','unsupported'])
  representations.append(dict(id_sha256=sha,kind=rep['kind'],state=state))
 objkeys={k[0]for k in chosen};losses=[]
 def loss(kind,count):
  if count:losses.append(dict(component=kind,count=count))
 for name,n in [('unselected_objects',len(objects)-len(objkeys)),('unselected_revisions',len(rev)-len(chosen)),('unselected_representations',len(reps)-len(selected_reps)),('unselected_dependencies',len(p['dependencies'])-len(dependencies))]:loss(name,n)
 def unresolved(e):return e['unresolved']or identity(e['source'])not in objkeys or(e['revision']is not None and(identity(e['source']),e['revision'],False)not in chosen)
 for key in sorted(chosen):
  for e in rev[key]['provenance']:
   if unresolved(e):finding('unresolved_core_reference',fp(ref_dict(key)))
 graph=[e for e in bundle['relations']if identity(e['from'])in objkeys or identity(e['to'])in objkeys]
 for edge in graph:
  if edge['unresolved']or identity(edge['from'])not in objkeys or identity(edge['to'])not in objkeys or any(unresolved(e)for e in edge['evidence']):finding('unresolved_core_reference',fp(edge['id']))
 included_assets={a for key in objkeys for a in objects[key]['attachments']}
 for name in selected_reps:
  out=reps[name]['output']
  if out['kind']=='training_dataset':included_assets.add(out['sha256'])
 vectors=[e for e in bundle['embeddings']if(identity(e['subject']),e['revision'],False)in chosen]
 for name,n in [('unselected_graph',len(bundle['relations'])-len(graph)),('unselected_vectors',len(bundle['embeddings'])-len(vectors)),('unselected_attachments',len(assets)-len(included_assets))]:loss(name,n)
 if r['target']=='text_view':
  for key in sorted(chosen):
   if rev[key]['text']is None:finding('text_missing',fp(ref_dict(key)),True)
  for name,n in [('original_bytes',sum(rev[k]['original']is not None for k in chosen)),('structured_data',sum(rev[k]['data']is not None for k in chosen)),('object_fields',sum(len(objects[k]['fields'])for k in objkeys)),('provenance',sum(len(rev[k]['provenance'])for k in chosen)),('timestamps',sum(len(rev[k]['times'])for k in chosen)),('attachments',len(included_assets)),('graph',len(graph)),('vectors',len(vectors)),('opaque_extensions',len(bundle['extensions'])),('profile_semantics',1),('revision_identity',len(chosen))]:loss(name,n)
 subject=fp(origin)
 if bundle['extensions']:finding('inert_extensions',subject)
 for code in ['source_claims_unverified','lifecycle_unsupported','privacy_and_secret_safety_unverified','target_not_executed']:finding(code,subject)
 result=dict(format='smem.platform-projection-plan/0',version=0,mapping_version='platform-projection/0.1',origin=origin,source_model_sha256=fp(s),request_sha256=H(request_data),target=r['target'],history=r['history'],revisions=[dict(reference_sha256=fp(ref_dict(k)),explicitly_selected=k in explicit)for k in sorted(chosen)],dependencies=dependencies,representations=representations,losses=losses,findings=findings,status='blocked'if any(f['blocking']for f in findings)else'review_required',safety=dict(SAFETY),plan_id='');result['plan_id']=fp(result);b.check();return result
