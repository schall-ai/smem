"""Complete shape/integrity/reference checks for the pinned exchange core.
Business semantics, authentication and optional extension semantics are separate.
"""
from .base import *
CAPS={'identity/1','content/1','history/1','provenance/1','graph/1','attachments/1','embeddings/1','extensions/1'}
KINDS={'conversation','message','memory','document','attachment','project','task','person','organization','entity','event'}
NUMBER=re.compile(r'-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?\Z')
def value(v,b,depth=0):
 require(depth<=32,'VALUE_DEPTH','limit');b.node();shape(v,['type'],['value']);kind=text(v['type']);require(kind in {'null','bool','integer','decimal','float64','text','binary','array','object'},'VALUE_KIND')
 if kind=='null':require(v.get('value')is None,'NULL_VALUE');b.add(1);return {'type':'null'}
 require('value'in v,'VALUE_PAYLOAD');x=v['value']
 if kind=='bool':boolean(x);b.add(1)
 elif kind in ['integer','decimal','text']:
  text(x);b.add(len(x.encode()))
  if kind!='text':require(NUMBER.fullmatch(x)is not None and(kind!='integer'or not any(c in x for c in '.eE')),'EXACT_NUMBER')
 elif kind=='float64':
  text(x);require(re.fullmatch('[0-9a-f]{16}',x)is not None,'FLOAT64_BITS');require(math.isfinite(struct.unpack('>d',bytes.fromhex(x))[0]),'FLOAT64_FINITE')
 elif kind=='binary':binary(x,b)
 elif kind=='array':x=[value(i,b,depth+1)for i in array(x,b,b.l.nodes)]
 else:
  require(type(x)is dict,'VALUE_MAP');x={k:value(i,b,depth+1)for k,i in sorted(x.items())}
  for k in x:text(k);b.add(len(k.encode()))
 return {'type':kind,'value':x}
def norm_id(v):return {k:v[k]for k in ['namespace','scope','id']}
def evidence(v,b):
 b.node();shape(v,['source','locator','unresolved'],['revision']);identity(v['source']);text(v['locator']);boolean(v['unresolved']);r=v.get('revision')
 if r is not None:text(r)
 return dict(source=norm_id(v['source']),revision=r,locator=v['locator'],unresolved=v['unresolved'])
def norm_raw(v,b):raw(v,b);return {k:v[k]for k in ['media_type','sha256','base64']}
def validate_bundle(v,b):
 shape(v,['format','version','required','scopes','objects','relations','attachments','embeddings','extensions']);require(v['format']=='smem.exchange/1'and uint(v['version'],4294967295)==1,'EXCHANGE_VERSION','unsupported')
 caps=array(v['required'],b);require(all(type(c)is str for c in caps)and len(set(caps))==len(caps),'CAPABILITIES');require(set(caps)<=CAPS,'REQUIRED_CAPABILITY','unsupported');require({'identity/1','content/1'}<=set(caps),'CORE_CAPABILITIES')
 scopes=[];scope_keys=set()
 for s in array(v['scopes'],b):
  shape(s,['namespace','scope','complete','deletion_semantics']);key=tuple(text(s[k],id=True)for k in ['namespace','scope']);boolean(s['complete']);boolean(s['deletion_semantics']);require(not s['deletion_semantics']and key not in scope_keys,'SCOPE');scope_keys.add(key);scopes.append({k:s[k]for k in ['namespace','scope','complete','deletion_semantics']})
 objects=[];index={}
 for o in array(v['objects'],b):
  b.node();shape(o,['id','kind','title','current','revisions','fields','attachments']);key=identity(o['id']);require(key not in index and key[:2]in scope_keys,'OBJECT_IDENTITY');require(o['kind']in KINDS,'OBJECT_KIND');text(o['title']);text(o['current']);revisions=[];seen=set()
  for r in array(o['revisions'],b):
   b.node();shape(r,['id','times','provenance'],['original','text','data']);rid=text(r['id'],nonempty=True);require(rid not in seen,'REVISION_COLLISION');seen.add(rid);original=norm_raw(r['original'],b)if r.get('original')is not None else None;t=r.get('text')
   if t is not None:text(t);b.add(len(t.encode()))
   data=value(r['data'],b)if r.get('data')is not None else None;require(type(r['times'])is dict,'TIMES');times={}
   for name,timestamp in sorted(r['times'].items()):
    text(name);shape(timestamp,['value','unit']);require(timestamp['unit']in ['unix_seconds','iso8601','source'],'TIME_UNIT');times[name]=dict(value=value(timestamp['value'],b),unit=timestamp['unit'])
   revisions.append(dict(id=rid,original=original,text=t,data=data,times=times,provenance=[evidence(e,b)for e in array(r['provenance'],b,b.l.nodes)]))
  require(revisions and o['current']in seen,'CURRENT_REVISION');require(type(o['fields'])is dict,'FIELDS');fields={k:value(x,b)for k,x in sorted(o['fields'].items())}
  for name in fields:text(name)
  attachments=array(o['attachments'],b,b.l.nodes)
  for x in attachments:text(x);b.node()
  obj=dict(id=norm_id(o['id']),kind=o['kind'],title=o['title'],current=o['current'],revisions=revisions,fields=fields,attachments=attachments);objects.append(obj);index[key]={r['id']:r for r in revisions}
 assets=[];asset_keys=set()
 for a in array(v['attachments'],b):
  shape(a,['sha256','media_type','bytes','omitted'],['data','external']);sha=digest(a['sha256']);require(sha not in asset_keys,'ASSET_COLLISION');asset_keys.add(sha);text(a['media_type'],nonempty=True);size=uint(a['bytes']);require(size<=b.l.decoded_bytes,'ASSET_LIMIT','limit');boolean(a['omitted']);data=a.get('data');require(a['omitted']==(data is None),'ASSET_PRESENCE')
  if data is not None:
   decoded=binary(data,b);require(len(decoded)==size and H(decoded)==sha,'ASSET_HASH')
  if a.get('external')is not None:text(a['external'])
  assets.append(dict(sha256=sha,media_type=a['media_type'],bytes=size,data=data,external=a.get('external'),omitted=a['omitted']))
 def resolved(e):
  b.ref()
  if not e['unresolved']:require(identity(e['source'])in index and(e['revision']is None or e['revision']in index[identity(e['source'])]),'EVIDENCE_REFERENCE')
 for o in objects:
  require(all(x in asset_keys for x in o['attachments']),'ASSET_REFERENCE')
  for r in o['revisions']:
   for e in r['provenance']:resolved(e)
 relations=[];rel_keys=set()
 for r in array(v['relations'],b,b.l.references):
  b.node();shape(r,['id','from','to','predicate','data','evidence','unresolved']);key=identity(r['id']);require(key not in rel_keys,'RELATION_COLLISION');rel_keys.add(key);fr=identity(r['from']);to=identity(r['to']);text(r['predicate'],nonempty=True);boolean(r['unresolved']);require(r['unresolved']or(fr in index and to in index),'RELATION_REFERENCE');ev=[evidence(e,b)for e in array(r['evidence'],b,b.l.nodes)]
  for e in ev:resolved(e)
  relations.append(dict(id=norm_id(r['id']),**{'from':norm_id(r['from'])},to=norm_id(r['to']),predicate=r['predicate'],data=value(r['data'],b),evidence=ev,unresolved=r['unresolved']))
 embeddings=[];vector_keys=set()
 for e in array(v['embeddings'],b):
  b.node();fields=['subject','revision','segment','model','model_digest','preprocessing','dimension','encoding','base64'];shape(e,fields);subject=identity(e['subject'])
  for k in ['revision','segment','model','model_digest','preprocessing']:text(e[k])
  key=(subject,*(e[k]for k in ['revision','segment','model','model_digest','preprocessing']));require(key not in vector_keys,'VECTOR_COLLISION');vector_keys.add(key);require(subject in index and e['revision']in index[subject],'VECTOR_REFERENCE');dim=uint(e['dimension'],4294967295);require(1<=dim<=65536 and e['encoding']=='f32le'and e['model']and e['model_digest'],'VECTOR_PROFILE');data=binary(e['base64'],b);require(len(data)==dim*4,'VECTOR_SIZE');require(all(math.isfinite(x[0])for x in struct.iter_unpack('<f',data)),'VECTOR_FINITE');embeddings.append({k:(norm_id(e[k])if k=='subject'else dim if k=='dimension'else e[k])for k in fields})
 extensions=[];names=set()
 for e in array(v['extensions'],b):
  shape(e,['namespace','required','raw']);text(e['namespace'],nonempty=True);boolean(e['required']);require(not e['required'],'REQUIRED_EXTENSION','unsupported');require(e['namespace']not in names,'EXTENSION_COLLISION');names.add(e['namespace']);extensions.append(dict(namespace=e['namespace'],required=False,raw=norm_raw(e['raw'],b)))
 b.check();return dict(format='smem.exchange/1',version=1,required=caps,scopes=scopes,objects=objects,relations=relations,attachments=assets,embeddings=embeddings,extensions=extensions)
def model_hash(bundle):return H(wire(bundle,True))
def fence(s):return '`'*max(3,1+max([len(m[0])for m in re.finditer('`+',s)]or[0]))
def markdown_view(bundle,b):
 parts=['# S-Mem semantic Markdown\n\nProfile: smem.markdown/1. Data blocks are inert text.\n']
 def block(s,kind,prefix=''):
  f=fence(s);parts.append(prefix+f+kind+'\n'+s+'\n'+f+'\n')
 for o in bundle['objects']:
  b.check();parts.append('\n## Object '+H(wire(o['id']))+'\n\n');block(o['title'],'text');block(wire(o['fields'],True).decode()[:-1],'json','\n')
  for r in o['revisions']:
   rev=wire(r['id']).decode();f=fence(rev);parts.append('\n'+f+'text\nRevision '+rev+'\n'+f+'\n')
   if r['data']is not None:block(wire(r['data'],True).decode()[:-1],'json','\n')
   if r['text']is not None:block(r['text'],'text','\n')
 result=''.join(parts).encode();require(len(result)<=b.l.input_bytes,'RENDER_LIMIT','limit');return result
def decode_carrier(profile,data,b):
 if profile=='exchange-json/1':return validate_bundle(parse(data,b),b)
 if profile=='exchange-markdown/1':
  marker=b'\n<!-- smem.markdown/1\n';require(marker in data,'MARKDOWN_CARRIER_REQUIRED');view,tail=data.rsplit(marker,1);lines=tail.split(b'\n');require(len(lines)==4 and lines[2:]==[b'-->',b''],'MARKDOWN_FRAMING');sha=lines[0].decode('ascii');digest(sha);require(H(view)==sha,'MARKDOWN_VIEW_HASH');payload=binary(lines[1].decode('ascii'),b);bundle=validate_bundle(parse(payload,b),b);require(markdown_view(bundle,b)==view,'MARKDOWN_STALE_VIEW');return bundle
 require(profile=='exchange-jsonl/1','PROFILE_UNSUPPORTED','unsupported');require(data.endswith(b'\n')and not data.startswith(b'\xef\xbb\xbf'),'JSONL_FRAMING');lines=data.splitlines(keepends=True);require(2<=len(lines)<=b.l.nodes,'JSONL_COUNT','limit');rows=[parse(line[:-1],b)for line in lines];header=rows[0];shape(header,['record','data']);require(header['record']=='header','JSONL_HEADER');h=header['data'];shape(h,['format','version','required','scopes']);require(h['format']=='smem.jsonl/1'and uint(h['version'])==1,'JSONL_VERSION','unsupported');bundle=dict(format='smem.exchange/1',version=Token('1'),required=h['required'],scopes=h['scopes'],objects=[],relations=[],attachments=[],embeddings=[],extensions=[]);mapping={k:(n,i)for i,(k,n)in enumerate([('object','objects'),('relation','relations'),('attachment','attachments'),('embedding','embeddings'),('extension','extensions')])};phase=0
 for row in rows[1:-1]:
  shape(row,['record','data']);require(row['record']in mapping,'JSONL_RECORD');name,i=mapping[row['record']];require(i>=phase,'JSONL_ORDER');phase=i;bundle[name].append(row['data'])
 end=rows[-1];shape(end,['record','data']);require(end['record']=='end','JSONL_END');shape(end['data'],['counts','prefix_sha256','model_sha256']);e=end['data'];counts=array(e['counts'],b,5);require(len(counts)==5 and [uint(x)for x in counts]==[len(bundle[n])for n in ['objects','relations','attachments','embeddings','extensions']],'JSONL_COUNTS');digest(e['prefix_sha256']);digest(e['model_sha256']);require(e['prefix_sha256']==H(b''.join(lines[:-1])),'JSONL_PREFIX_HASH');bundle=validate_bundle(bundle,b);require(e['model_sha256']==model_hash(bundle),'JSONL_MODEL_HASH');return bundle
