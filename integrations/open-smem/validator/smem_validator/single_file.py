"""Independent portable-file1 reader; memory-only closed inventory, never extraction."""
from .base import *
from .containers import generated_directory
from .exchange import model_hash
MAGIC=b'SMEMP01\n'
END=b'SMEMEND\n'
def decode(data,b):
 b.check();require(len(data)>=32 and data[:8]==MAGIC,'PORTABLE_MAGIC','unsupported')
 require(data[8:16]==bytes([1,0,0,0,32,0,0,0]),'PORTABLE_HEADER_VERSION_FLAGS','unsupported')
 n,body=struct.unpack('<QQ',data[16:32]);require(0<n<=1024*1024,'PORTABLE_INDEX_LIMIT','limit');total=32+n+body+72
 require(total<=min(b.l.input_bytes,64*1024*1024),'PORTABLE_FILE_LIMIT','limit');require(len(data)==total,'PORTABLE_FILE_LENGTH');commit=total-72
 require(data[-8:]==END and H(data[:commit]).encode()==data[commit:-8],'PORTABLE_COMMIT')
 raw=data[32:32+n];m=parse(raw,b);shape(m,['format','version','profile','required','model_sha256','entries'])
 require(m['format']=='smem.portable-index/1'and uint(m['version'])==1 and m['profile']=='smem.directory/1'and m['required']==['smem.directory/1','smem.exchange/1'],'PORTABLE_REQUIRED_PROFILE_UNSUPPORTED','unsupported');digest(m['model_sha256'])
 entries=array(m['entries'],b,min(b.l.files,4096));require(entries,'PORTABLE_INDEX_LIMIT');names=[];end=0;files={}
 for e in entries:
  b.node();shape(e,['path','offset','bytes','sha256']);text(e['path']);digest(e['sha256']);names.append(e['path']);offset=uint(e['offset']);size=uint(e['bytes']);require(offset==end and end+size<=body,'PORTABLE_MEMBER_RANGE');end+=size
  content=data[32+n+offset:32+n+end];require(H(content)==e['sha256'],'PORTABLE_MEMBER_HASH');files[e['path']]=content
 paths(names);require(names==sorted(names)and end==body and 'data.json'in files and 'smem.directory.json'in files,'PORTABLE_CLOSED_INVENTORY')
 class Snapshot:
  def __init__(self):self.cache=files
  def get(self,name):require(name in self.cache,'PORTABLE_CLOSED_INVENTORY');return self.cache[name]
  def finish(self):b.check()
 bundle=generated_directory(Snapshot(),b)
 directory_manifest=parse(files['smem.directory.json'],b)
 listed=[dict(path=e['path'],bytes=uint(e['bytes']),sha256=e['sha256'],role=e['role'])for e in directory_manifest['files']]
 require(set(files)=={'smem.directory.json'}|{e['path']for e in listed},'PORTABLE_CLOSED_INVENTORY')
 canonical=dict(format=directory_manifest['format'],version=uint(directory_manifest['version']),model_sha256=directory_manifest['model_sha256'],files=listed)
 require(files['smem.directory.json']==wire(canonical,True)[:-1],'PORTABLE_DIRECTORY_BINDING')
 require(model_hash(bundle)==m['model_sha256'],'PORTABLE_MODEL_HASH');b.check();return bundle,len(entries)
