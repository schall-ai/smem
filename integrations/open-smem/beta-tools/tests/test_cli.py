"""Studio-only integration QA for the normal, non-test beta executable."""
import base64,copy,hashlib,json,os,pathlib,subprocess,tempfile,unittest
BIN=pathlib.Path(os.environ['SMEM_BETA_BIN']);FIX=pathlib.Path(os.environ['SMEM_BETA_FIXTURE']);OUT=pathlib.Path(os.environ['SMEM_BETA_RESULTS'])
H=lambda b:hashlib.sha256(b).hexdigest()
class PortableBeta(unittest.TestCase):
 @classmethod
 def setUpClass(cls):cls.model=json.loads(FIX.read_bytes());OUT.mkdir(mode=0o700,parents=True,exist_ok=True)
 def setUp(self):self.temp=tempfile.TemporaryDirectory();self.root=pathlib.Path(self.temp.name);self.counter=0
 def tearDown(self):self.temp.cleanup()
 def file(self,value,name=None):
  self.counter+=1;p=self.root/(name or(str(self.counter)+'.json'));p.write_bytes(value if type(value)is bytes else json.dumps(value,ensure_ascii=False,separators=(',',':')).encode());p.chmod(0o600);return p
 def call(self,*args,ok=True,extra=None):
  p=subprocess.run([str(BIN),*map(str,args)],cwd=self.root,env={'PATH':'/usr/bin:/bin',**(extra or {})},capture_output=True,timeout=40)
  if ok:self.assertEqual(p.returncode,0,p.stderr)
  else:
   self.assertEqual(p.returncode,2,p.stderr);v=json.loads(p.stderr);self.assertEqual(v['status'],'rejected');self.assertFalse(v['native_import']);self.assertFalse(v['content_included'])
  return p
 def pack(self,model=None,name='output.smemp'):
  source=self.file(self.model if model is None else model);out=self.root/name;self.call('pack','json',source,out,'--new');return source,out
 def test_help_version_and_command_help_without_input(self):
  self.assertIn(b'pack',self.call('--help').stdout);self.assertIn(b'developer preview',self.call('--version').stdout);self.assertEqual(self.call('pack','--help').stdout,self.call('--help').stdout)
 def test_capabilities_no_native_app_database_or_model(self):
  v=json.loads(self.call('capabilities').stdout);self.assertEqual(v['formats'],['json','markdown','jsonl']);self.assertEqual(v['container'],'portable-file/1')
  for flag in ['native_import','app_connection','database_backend','model_calls','account_required','public_release']:self.assertIs(v[flag],False)
 def test_json_carrier_roundtrip_and_report_hash(self):
  source,out=self.pack();check=json.loads(self.call('check',out).stdout);self.assertEqual(check['input_sha256'],H(out.read_bytes()));export=self.root/'recovered.json';r=json.loads(self.call('unpack',out,'json',export,'--new').stdout);self.assertEqual(json.loads(export.read_bytes()),self.model);self.assertEqual(r['output_sha256'],H(export.read_bytes()));self.assertIsNone(r['conformance_awarded']);self.assertFalse(r['optional_extension_semantics_checked']);self.assertEqual(source.read_bytes(),json.dumps(self.model,ensure_ascii=False,separators=(',',':')).encode());(OUT/'example.smemp').write_bytes(out.read_bytes());(OUT/'example.json').write_bytes(export.read_bytes())
 def format_roundtrip(self,fmt):
  source=self.file(self.model);text=self.root/('bound.'+fmt);self.call('convert','json',source,fmt,text,'--new');carrier=self.root/'carrier';self.call('pack',fmt,text,carrier,'--new');result=self.root/'result.json';self.call('unpack',carrier,'json',result,'--new');self.assertEqual(json.loads(result.read_bytes()),self.model)
 def test_bound_markdown_roundtrip(self):self.format_roundtrip('markdown')
 def test_bound_jsonl_roundtrip(self):self.format_roundtrip('jsonl')
 def test_convert_all_formats_then_validate(self):
  source=self.file(self.model)
  for fmt in ['json','markdown','jsonl']:
   out=self.root/('converted.'+fmt);self.call('convert','json',source,fmt,out,'--new');v=json.loads(self.call('validate',fmt,out).stdout);self.assertEqual(v['validation_scope'],'portable-carrier-and-semantic-core')
 def test_no_clobber_for_all_write_commands(self):
  source,carrier=self.pack();out=self.file(b'PRESERVE_OUTPUT',name='existing');before=out.read_bytes()
  for args in [('pack','json',source,out,'--new'),('unpack',carrier,'json',out,'--new'),('convert','json',source,'json',out,'--new')]:self.call(*args,ok=False);self.assertEqual(out.read_bytes(),before)
 def test_same_input_output_is_refused_and_original_retained(self):
  source=self.file(self.model);before=source.read_bytes();self.call('pack','json',source,source,'--new',ok=False);self.call('convert','json',source,'json',source,'--new',ok=False);self.assertEqual(source.read_bytes(),before)
 def test_relative_unicode_and_space_paths(self):
  self.file(self.model,name='Quelle ä.json');self.call('pack','json','Quelle ä.json','Ausgabe ä.smemp','--new');self.call('unpack','Ausgabe ä.smemp','json','Zurück ä.json','--new');self.assertEqual(json.loads((self.root/'Zurück ä.json').read_bytes()),self.model)
 def test_new_flag_required_before_any_publication(self):
  source,carrier=self.pack();out=self.root/'absent'
  for args in [('pack','json',source,out),('unpack',carrier,'json',out),('convert','json',source,'json',out)]:self.call(*args,ok=False);self.assertFalse(out.exists())
 def test_unknown_native_auto_commands_and_formats_fail_closed(self):
  for args in [('native','/absent'),('apply','/absent'),('auto','/absent'),('validate','native','/absent'),('pack','auto','/absent','/absent','--new'),('unpack','/absent','native','/absent','--new')]:self.call(*args,ok=False)
 def test_native_magic_is_not_a_portable_carrier(self):
  p=self.file(b'SMEMV1'+b'\0'*400);self.call('check',p,ok=False);self.call('unpack',p,'json',self.root/'absent','--new',ok=False);self.assertFalse((self.root/'absent').exists())
 def test_native_required_capability_is_not_awarded_or_converted(self):
  value=copy.deepcopy(self.model);value['required'].append('native-roundtrip/1');p=self.file(value);out=self.root/'absent'
  for args in [('validate','json',p),('pack','json',p,out,'--new'),('convert','json',p,'json',out,'--new')]:self.call(*args,ok=False);self.assertFalse(out.exists())
 def test_unknown_required_extension_is_refused(self):
  v=copy.deepcopy(self.model);data=b'public opaque';v['extensions'].append(dict(namespace='example.beta.unknown/9',required=True,raw=dict(media_type='application/octet-stream',sha256=H(data),base64=base64.b64encode(data).decode())));self.call('validate','json',self.file(v),ok=False)
 def test_opaque_optional_bytes_preserved_without_execution(self):
  v=copy.deepcopy(self.model);data=b'INERT PUBLIC SCRIPT CANARY';v['extensions'].append(dict(namespace='example.beta.inert/0',required=False,raw=dict(media_type='application/octet-stream',sha256=H(data),base64=base64.b64encode(data).decode())));_,out=self.pack(v);result=self.root/'out.json';self.call('unpack',out,'json',result,'--new');self.assertEqual(json.loads(result.read_bytes())['extensions'],v['extensions']);self.assertFalse((self.root/'INERT PUBLIC SCRIPT CANARY').exists())
 def test_duplicate_keys_and_invalid_json_fail_without_payload_echo(self):
  for raw in [b'{"format":"CANARY_PRIVATE_PUBLIC_TEST","format":"other"}',b'{"CANARY_PRIVATE_PUBLIC_TEST":']:
   p=self.file(raw,name='CANARY_FILENAME');r=self.call('validate','json',p,ok=False);self.assertNotIn(b'CANARY',r.stdout+r.stderr);p.unlink()
 def test_invalid_exact_numeric_tokens_refused(self):
  v=copy.deepcopy(self.model);v['objects'][0]['revisions'][0]['data']=dict(type='integer',value='01');self.call('validate','json',self.file(v),ok=False)
 def test_opaque_hash_mismatch_refused(self):
  v=copy.deepcopy(self.model);data=b'opaque';v['extensions'].append(dict(namespace='example.beta.inert/0',required=False,raw=dict(media_type='application/octet-stream',sha256='0'*64,base64=base64.b64encode(data).decode())));self.call('validate','json',self.file(v),ok=False)
 def test_symlink_input_refused_for_stream_and_carrier(self):
  source,carrier=self.pack()
  for p,command in [(source,('validate','json')),(carrier,('check',))]:
   link=self.root/('link-'+p.name);link.symlink_to(p);self.call(*command,link,ok=False)
 def test_hardlinked_input_refused(self):
  source=self.file(self.model);os.link(source,self.root/'second');self.call('validate','json',source,ok=False)
 def test_directory_and_fifo_refused_without_blocking(self):
  fifo=self.root/'fifo';os.mkfifo(fifo)
  for p in [self.root,fifo]:self.call('validate','json',p,ok=False);self.call('check',p,ok=False)
 def test_symlink_target_does_not_replace_link_or_target(self):
  source=self.file(self.model);keep=self.file(b'KEEP');link=self.root/'link';link.symlink_to(keep);self.call('pack','json',source,link,'--new',ok=False);self.assertTrue(link.is_symlink());self.assertEqual(keep.read_bytes(),b'KEEP')
 def test_target_parent_is_not_implicitly_created(self):
  source=self.file(self.model);out=self.root/'missing'/'new';self.call('pack','json',source,out,'--new',ok=False);self.assertFalse(out.parent.exists())
 def test_carrier_truncation_and_commit_corruption_refused(self):
  _,out=self.pack();raw=out.read_bytes()
  for b in [raw[:-1],raw[:40],raw[:-10]+b'xx'+raw[-8:]]:self.call('check',self.file(b),ok=False)
 def test_beta_object_budget_refuses_large_model_without_partial_output(self):
  ident=lambda n:dict(namespace='example.beta',scope='public-synthetic',id=str(n));v=dict(format='smem.exchange/1',version=1,required=['identity/1','content/1'],scopes=[dict(namespace='example.beta',scope='public-synthetic',complete=False,deletion_semantics=False)],objects=[dict(id=ident(n),kind='entity',title='',current='v1',revisions=[dict(id='v1',original=None,text='public',data=None,times={},provenance=[])],fields={},attachments=[])for n in range(1001)],relations=[],attachments=[],embeddings=[],extensions=[]);p=self.file(v);out=self.root/'absent';self.call('pack','json',p,out,'--new',ok=False);self.assertFalse(out.exists())
 def test_private_new_outputs_and_normal_build_ignores_test_hook(self):
  source=self.file(self.model);out=self.root/'normal';self.call('pack','json',source,out,'--new',extra={'SMEM_U04_CRASH_POINT':'before-rename'});self.assertEqual(out.stat().st_mode&0o777,0o600);self.call('check',out)
if __name__=='__main__':unittest.main(verbosity=2)
