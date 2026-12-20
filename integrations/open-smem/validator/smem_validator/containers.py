"""Descriptor-relative selected containers and passive foreign integrity."""
from .exchange import *
def directory_view(o):
 text_value=next(r['text']or''for r in o['revisions']if r['id']==o['current']);f='`'*(o['title'].count('`')+text_value.count('`')+5);return ('# S-Mem bound view\n\nRead-only view; full semantic data in data.json.\n\nIdentity: '+wire(o['id']).decode()+'\n\n'+f+'text\n'+o['title']+'\n\n'+text_value+'\n'+f+'\n').encode()
def generated_directory(root,b):
 data=root.get('smem.directory.json');m=parse(data,b);shape(m,['format','version','model_sha256','files']);require(m['format']=='smem.directory/1'and uint(m['version'])==1,'DIRECTORY_VERSION','unsupported');digest(m['model_sha256']);entries=array(m['files'],b,b.l.files-1);paths([e['path']for e in entries]);given=[]
 for e in entries:shape(e,['path','bytes','sha256','role']);digest(e['sha256']);require(e['role']in ['data','view','attachment'],'DIRECTORY_ROLE');given.append(dict(path=e['path'],bytes=uint(e['bytes']),sha256=e['sha256'],role=e['role']))
 require(any(e['path']=='data.json'and e['role']=='data'for e in given),'DIRECTORY_DATA');bundle=decode_carrier('exchange-json/1',root.get('data.json'),b);files={'data.json':wire(bundle,True)}
 for o in bundle['objects']:files['views/'+H(wire(o['id']))+'.md']=directory_view(o)
 for a in bundle['attachments']:
  if a['data']is not None:files['assets/'+a['sha256']+'.bin']=base64.b64decode(a['data'])
 expected=[dict(path=p,bytes=len(raw),sha256=H(raw),role='data'if p=='data.json'else'view'if p.startswith('views/')else'attachment')for p,raw in sorted(files.items())];require(given==expected and m['model_sha256']==model_hash(bundle),'DIRECTORY_MODEL_BINDING')
 for e in given:
  data=root.get(e['path']);require(H(data)==e['sha256']and len(data)==e['bytes'],'DIRECTORY_FILE_HASH')
 root.finish();return bundle

def markdown_selection(root,b):
 m=parse(root.get('smem-markdown-manifest.json'),b);shape(m,['format','version','files']);require(m['format']=='smem.markdown-directory/1'and uint(m['version'])==1,'SELECTION_VERSION','unsupported');entries=array(m['files'],b,b.l.files-1);paths([e['path']for e in entries]);ids=set()
 for e in entries:
  shape(e,['path','sha256','id','kind','media_type']);require(e['path']!='smem-markdown-manifest.json'and e['kind']in ['markdown','attachment'],'SELECTION_KIND');digest(e['sha256']);key=identity(e['id']);require(key not in ids,'SELECTION_ID_COLLISION');ids.add(key);text(e['media_type']);data=root.get(e['path']);require(H(data)==e['sha256'],'SELECTION_HASH')
  if e['kind']=='markdown':
   try:data.decode('utf-8','strict')
   except UnicodeError:raise Failure('MARKDOWN_UTF8')
 root.finish();return len(entries)

def foreign_integrity(root,b):
 # Inventory first, no archive extraction, no URI/schema/signature trust.
 inventory=[];stack=[(os.dup(root.fd),'')];entries=0
 try:
  while stack:
   fd,prefix=stack.pop()
   try:
    before=os.fstat(fd);names=sorted(os.listdir(fd));require(names or not prefix,'EMPTY_DIRECTORY')
    for name in names:
     b.check();entries+=1;require(entries<=8192,'ENTRY_LIMIT','limit');path=prefix+name;portable(path);info=os.stat(name,dir_fd=fd,follow_symlinks=False)
     if stat.S_ISDIR(info.st_mode):
      child=os.open(name,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW|os.O_CLOEXEC,dir_fd=fd);opened=os.fstat(child);require((opened.st_ino,opened.st_dev)==(info.st_ino,info.st_dev),'PATH_CHANGED');stack.append((child,path+'/'))
     else:require(stat.S_ISREG(info.st_mode)and info.st_nlink==1,'REGULAR_SINGLE_LINK');require(info.st_size<=16*1024*1024,'FOREIGN_FILE_LIMIT','limit');inventory.append(path);require(len(inventory)<=b.l.files,'FILE_LIMIT','limit');root.get(path)
    after=os.fstat(fd);require(names==sorted(os.listdir(fd))and before.st_mtime_ns==after.st_mtime_ns and before.st_ctime_ns==after.st_ctime_ns,'DIRECTORY_CHANGED')
   finally:os.close(fd)
 finally:
  for fd,_ in stack:os.close(fd)
 paths(inventory);require(len(root.cache.get('manifest.json',b''))<=1024*1024,'FOREIGN_MANIFEST_LIMIT','limit');manifest=parse(root.cache.get('manifest.json',b''),b);require(type(manifest)is dict,'MANIFEST');required=['format','conformanceLevel','files','counts'];require(set(required)<=manifest.keys(),'MANIFEST_FIELDS');require(manifest['format']in ['1.0.0','1.1.0'],'FOREIGN_VERSION','unsupported');text(manifest['conformanceLevel']);files=array(manifest['files'],b,b.l.files);names=[e['path']for e in files];paths(names);expected={};counts={}
 for e in files:
  require(type(e)is dict and {'path','sha256','bytes'}<=e.keys(),'FOREIGN_FILE');p=e['path'];require(p not in ['manifest.json','CHECKSUMS','manifest.sig'],'FOREIGN_METADATA_LISTING');digest(e['sha256']);size=uint(e['bytes']);require(size<=16*1024*1024,'FOREIGN_FILE_LIMIT','limit');data=root.get(p);require(len(data)==size and H(data)==e['sha256'],'FOREIGN_FILE_HASH');expected[p]=e
  kind='tombstone'if p=='audit/tombstones.jsonl'else'log'if p=='audit/log.jsonl'else p[6:-6]if p.startswith('items/')and p.endswith('.jsonl')and p.count('/')==1 else None
  if kind is not None:
   require(bool(kind),'FOREIGN_KIND');require(data and data.endswith(b'\n')and b'\r'not in data,'FOREIGN_RECORD_FRAMING');rows=data[:-1].split(b'\n');counts[kind]=counts.get(kind,0)+len(rows)
   for line in rows:require(len(line)<=1024*1024,'FOREIGN_LINE_LIMIT','limit');require(type(parse(line,b))is dict,'FOREIGN_RECORD_OBJECT')
  else:require(p.startswith('embeddings/'),'FOREIGN_LAYOUT')
 require(set(inventory)==set(expected)|{'manifest.json','CHECKSUMS'}|({'manifest.sig'}if'manifest.sig'in inventory else set()),'FOREIGN_CLOSED_INVENTORY');checks=''.join(expected[p]['sha256']+'  '+p+'\n'for p in sorted(expected)).encode();require(root.get('CHECKSUMS')==checks,'FOREIGN_CHECKSUMS')
 if 'bundleDigest'in manifest:require(manifest['format']=='1.1.0'and manifest['bundleDigest']==H(checks),'FOREIGN_BUNDLE_DIGEST')
 require(type(manifest['counts'])is dict,'FOREIGN_COUNTS');declared={k:uint(v)for k,v in manifest['counts'].items()};require(all(v==counts.get(k,0)for k,v in declared.items())and set(counts)<=set(declared),'FOREIGN_COUNTS');require(sum(counts.values())<=b.l.records,'FOREIGN_RECORD_LIMIT','limit');root.finish();return sum(counts.values())
