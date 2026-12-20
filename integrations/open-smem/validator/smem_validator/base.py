"""Independent bounded primitives. No reference SDK, schema fetch or plugin calls."""
import base64,hashlib,json,math,os,re,stat,struct,time,unicodedata
from dataclasses import dataclass
class Failure(Exception):
 def __init__(self,code,status='invalid'):self.code=code;self.status=status
class Token(str):pass
def require(ok,code,status='invalid'):
 if not ok:raise Failure(code,status)
H=lambda b:hashlib.sha256(b).hexdigest()
@dataclass(frozen=True)
class Limits:
 input_bytes:int=64*1024*1024
 decoded_bytes:int=64*1024*1024
 nodes:int=1000000
 records:int=100000
 references:int=200000
 files:int=4096
 depth:int=96
 seconds:float=30.0
 def __post_init__(self):
  maximum={'input_bytes':64*1024*1024,'decoded_bytes':64*1024*1024,'nodes':1000000,'records':100000,'references':200000,'files':4096,'depth':96,'seconds':30.0}
  for k,v in maximum.items():
   x=getattr(self,k);require((type(x)is int if k!='seconds'else type(x)in [int,float]and math.isfinite(x))and 0<x<=v,'LIMIT_CONFIGURATION')
class Budget:
 def __init__(self,limits=None,cancel=None):self.l=limits or Limits();self.start=time.monotonic();self.cancel=cancel;self.bytes=0;self.values=0;self.refs=0;self.parsed=0;self.input_total=0
 def check(self):
  require(not(self.cancel and self.cancel.is_set()),'CANCELLED','limit');require(time.monotonic()-self.start<self.l.seconds,'DEADLINE','limit')
 def node(self,n=1):self.check();self.values+=n;require(self.values<=self.l.nodes,'NODE_LIMIT','limit')
 def ref(self,n=1):self.check();self.refs+=n;require(self.refs<=self.l.references,'REFERENCE_LIMIT','limit')
 def add(self,n):self.check();self.bytes+=n;require(self.bytes<=self.l.decoded_bytes,'DECODED_LIMIT','limit')
def text(v,nonempty=False,id=False):
 require(type(v)is str,'STRING');raw=v.encode('utf-8','strict');require(len(raw)<=8*1024*1024,'STRING_LIMIT','limit')
 if nonempty:require(bool(v),'EMPTY_STRING')
 if id:require(v and len(raw)<=1024 and all(unicodedata.category(c)!='Cc'for c in v),'IDENTIFIER')
 return v
def boolean(v):require(type(v)is bool,'BOOLEAN');return v
def uint(v,maximum=18446744073709551615):
 require(type(v)is Token and re.fullmatch(r'0|[1-9][0-9]*',v)is not None and len(v)<=20,'INTEGER_TOKEN');n=int(v);require(n<=maximum,'INTEGER_RANGE');return n
def shape(v,required,optional=()):
 require(type(v)is dict and set(required)<=v.keys()<=set(required)|set(optional),'OBJECT_SHAPE');return v
def array(v,b,cap=None):require(type(v)is list and len(v)<=(cap if cap is not None else b.l.records),'ARRAY_LIMIT');return v
def digest(v):text(v);require(re.fullmatch('[0-9a-f]{64}',v)is not None,'SHA256');return v
def identity(v):shape(v,['namespace','scope','id']);return tuple(text(v[k],id=True)for k in ['namespace','scope','id'])
def binary(v,b):
 require(type(v)is str,"STRING");require(len(v)<=((b.l.decoded_bytes+2)//3)*4,'BASE64_LIMIT','limit')
 try:r=base64.b64decode(v,validate=True)
 except(ValueError,TypeError):raise Failure('BASE64')
 require(base64.b64encode(r).decode()==v,'BASE64_CANONICAL');b.add(len(r));return r
def raw(v,b):
 shape(v,['media_type','sha256','base64']);text(v['media_type'],nonempty=True);digest(v['sha256']);data=binary(v['base64'],b);require(H(data)==v['sha256'],'RAW_HASH');return data
def parse(data,b):
 b.check();require(len(data)<=b.l.input_bytes,'INPUT_LIMIT','limit');require(not data.startswith(b'\xef\xbb\xbf'),'BOM')
 try:s=data.decode('utf-8','strict')
 except UnicodeError:raise Failure('UTF8')
 # Preflight structural depth/token ceilings before the C JSON parser allocates.
 depth=0;quoted=False;escape=False;count=0
 for i,c in enumerate(s):
  if i%4096==0:b.check()
  if quoted:
   if escape:escape=False
   elif c=='\\':escape=True
   elif c=='"':quoted=False
  elif c=='"':quoted=True;count+=1
  elif c in '[{':depth+=1;count+=1;require(depth<=b.l.depth,'JSON_DEPTH','limit')
  elif c in ']}':depth-=1
  elif c in ',:':count+=1
  if count>b.l.nodes*3:raise Failure('JSON_NODE_LIMIT','limit')
 def pairs(rows):
  d={}
  for k,v in rows:require(k not in d,'DUPLICATE_KEY');d[k]=v
  return d
 def constant(_):raise Failure('NONFINITE_JSON')
 try:v=json.loads(s,object_pairs_hook=pairs,parse_int=Token,parse_float=Token,parse_constant=constant)
 except(Failure,UnicodeError):raise
 except(ValueError,RecursionError):raise Failure('JSON_SYNTAX')
 todo=[(v,0)];n=0
 while todo:
  x,d=todo.pop();n+=1;b.parsed+=1;require(b.parsed<=b.l.nodes,'JSON_NODE_LIMIT','limit');require(d<=b.l.depth,'JSON_DEPTH','limit');b.check()
  if type(x)is dict:
   for k,val in x.items():text(k);todo.append((val,d+1))
  elif type(x)is list:todo.extend((val,d+1)for val in x)
  elif type(x)is str:x.encode("utf-8","strict")
 return v
# These encodings implement only the version-pinned serde struct/map layout,
# never general JCS. Semantic number tokens are string payloads.
def wire(v,pretty=False):return (json.dumps(v,ensure_ascii=False,allow_nan=False,indent=2 if pretty else None,separators=(',',': ')if pretty else(',',':'))+('\n'if pretty else'')).encode('utf-8')
def file_bytes(path,b):
 b.check();fd=os.open(path,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK|os.O_CLOEXEC)
 try:return read_fd(fd,b)
 finally:os.close(fd)
def read_fd(fd,b):
 before=os.fstat(fd);require(stat.S_ISREG(before.st_mode)and before.st_nlink==1,'REGULAR_SINGLE_LINK');require(before.st_size<=b.l.input_bytes-b.input_total,'INPUT_LIMIT','limit');parts=[];n=0
 while True:
  b.check();chunk=os.read(fd,min(65536,b.l.input_bytes+1-n))
  if not chunk:break
  n+=len(chunk);require(n<=b.l.input_bytes,'INPUT_LIMIT','limit');parts.append(chunk)
 after=os.fstat(fd);fields=['st_dev','st_ino','st_size','st_mtime_ns','st_ctime_ns','st_nlink'];require(all(getattr(before,k)==getattr(after,k)for k in fields)and n==before.st_size,'SOURCE_CHANGED');b.input_total+=n;return b''.join(parts)
def portable(path):
 text(path,nonempty=True);parts=path.split('/');require(len(path)<=1024 and len(parts)<=16,'PATH_LIMIT');require(all(re.fullmatch('[A-Za-z0-9._-]+',p)and len(p)<=255 and p not in ['.','..']and not p.endswith('.')and p.split('.')[0].lower()not in {'con','prn','aux','nul',*('com'+str(i)for i in range(1,10)),*('lpt'+str(i)for i in range(1,10))}for p in parts),'PORTABLE_PATH');return parts
def paths(names):
 keys=set()
 for name in names:
  portable(name);key=name.lower();require(key not in keys,'PATH_ALIAS');keys.add(key)
 for key in keys:require(not any('/'.join(key.split('/')[:i])in keys for i in range(1,len(key.split('/')))),'PATH_PREFIX')
class Directory:
 def __init__(self,path,b):self.b=b;self.fd=os.open(path,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW|os.O_CLOEXEC);self.cache={};self.total=0;self.before=os.fstat(self.fd)
 def close(self):os.close(self.fd)
 def get(self,name):
  self.b.check()
  if name in self.cache:return self.cache[name]
  require(len(self.cache)<self.b.l.files,'FILE_LIMIT','limit');parts=portable(name);fd=os.dup(self.fd)
  try:
   for i,p in enumerate(parts):
    info=os.stat(p,dir_fd=fd,follow_symlinks=False);require(not stat.S_ISLNK(info.st_mode),'SYMLINK');flags=os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK|os.O_CLOEXEC
    if i+1<len(parts):require(stat.S_ISDIR(info.st_mode),'PATH_DIRECTORY');flags|=os.O_DIRECTORY
    new=os.open(p,flags,dir_fd=fd);os.close(fd);fd=new;opened=os.fstat(fd);require((info.st_dev,info.st_ino)==(opened.st_dev,opened.st_ino),'PATH_CHANGED')
   data=read_fd(fd,self.b);self.total+=len(data);require(self.total<=self.b.l.input_bytes,'DIRECTORY_TOTAL_LIMIT','limit');self.cache[name]=data;return data
  finally:os.close(fd)
 def finish(self):
  now=os.fstat(self.fd);require(self.before.st_ino==now.st_ino and self.before.st_mtime_ns==now.st_mtime_ns and self.before.st_ctime_ns==now.st_ctime_ns,'DIRECTORY_CHANGED');self.b.check()
