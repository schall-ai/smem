import json,os,signal,sys,tempfile,threading,unittest
from pathlib import Path
from unittest.mock import patch
from smem_validator import validate,Limits,describe
from smem_validator.base import Budget,Failure,parse,paths
from smem_validator.api import _equal
class ValidatorTests(unittest.TestCase):
 def setUp(self):self.tmp=tempfile.TemporaryDirectory();self.root=Path(self.tmp.name)
 def tearDown(self):self.tmp.cleanup()
 def file(self,name,data):p=self.root/name;p.write_bytes(data);return p
 def test_unknown_profile_does_not_open_source(self):
  with patch('os.open',side_effect=AssertionError('must not open')):r=validate('future/9','/never-open')
  self.assertEqual(r['status'],'unsupported');self.assertFalse(r['native_import'])
 def test_no_sdk_or_database_modules_loaded(self):
  self.assertFalse(any(x.startswith(('schall_smem','sqlite3','jsonschema'))for x in sys.modules));self.assertEqual(len(describe()['profiles']),11)
 def test_cancellation_has_no_source_io(self):
  cancel=threading.Event();cancel.set()
  with patch('os.open',side_effect=AssertionError('must not open')):r=validate('exchange-json/1','/never-open',cancel=cancel)
  self.assertEqual(r['status'],'limit');self.assertEqual(r['diagnostics'],[{'code':'CANCELLED'}])
 def test_input_budget_rejection_without_truncation(self):
  p=self.file('data',b'{} ');r=validate('exchange-json/1',p,Limits(input_bytes=1));self.assertEqual(r['status'],'limit');self.assertEqual(p.read_bytes(),b'{} ')
 def test_node_budget_applies_before_semantic_acceptance(self):
  with self.assertRaises(Failure):parse(b'[0,1,2]',Budget(Limits(nodes=2)))
 def test_deadline_is_cooperative_and_reported(self):
  b=Budget();b.start-=31
  with self.assertRaises(Failure)as c:b.check()
  self.assertEqual(c.exception.code,'DEADLINE')
 def test_larger_or_invalid_limit_configuration_rejected(self):
  for args in [{'input_bytes':64*1024*1024+1},{'seconds':float('nan')},{'nodes':0}]:
   with self.assertRaises(Failure):Limits(**args)
 def test_file_symlink_hardlink_fifo_directory_rejected(self):
  p=self.file('real',b'{}');link=self.root/'link';link.symlink_to(p);hard=self.root/'hard';os.link(p,hard);fifo=self.root/'fifo';os.mkfifo(fifo)
  for f in [link,hard,fifo,self.root]:self.assertNotEqual(validate('exchange-json/1',f)['status'],'valid')
 def test_directory_root_symlink_rejected(self):
  actual=self.root/'dir';actual.mkdir();link=self.root/'dir-link';link.symlink_to(actual,target_is_directory=True);self.assertEqual(validate('smem-directory/1',link)['status'],'io_error')
 def test_case_alias_and_prefix_collision_rejected(self):
  for names in [['a','A'],['A/file','a'],['a','a/file']]:
   with self.assertRaises(Failure):paths(names)
 def test_unicode_duplicate_keys_are_detected(self):
  with self.assertRaises(Failure)as c:parse(b'{"a":1,"\\u0061":2}',Budget())
  self.assertEqual(c.exception.code,'DUPLICATE_KEY')
 def test_plan_comparison_ignores_member_order_but_not_types(self):
  self.assertTrue(_equal({'a':1,'b':False},{'b':False,'a':1}));self.assertFalse(_equal({'b':0},{'b':False}));self.assertFalse(_equal(['1'],[1]))
 def test_report_contains_no_source_path_or_values(self):
  marker='PUBLIC_SECRET_CANARY_NEVER_ECHO';p=self.file(marker,b'{"'+marker.encode()+b'":1}');r=validate('exchange-json/1',p);text=json.dumps(r);self.assertNotIn(marker,text);self.assertNotIn(str(self.root),text)
 def test_no_signature_or_authority_award(self):
  r=validate('exchange-json/1',self.file('data',b'{}'))
  for key in ['authentication','source_authority','native_import','lifecycle_applied','privacy_closure_verified','secret_safety_verified','signature_trust_checked']:self.assertIs(r[key],False)
  self.assertIsNone(r['conformance_awarded'])

 def test_related_inputs_share_one_total_byte_budget(self):
  from smem_validator.base import file_bytes
  first=self.file('first',b'{}');second=self.file('second',b'{}');b=Budget(Limits(input_bytes=3));self.assertEqual(file_bytes(first,b),b'{}')
  with self.assertRaises(Failure)as c:file_bytes(second,b)
  self.assertEqual(c.exception.code,'INPUT_LIMIT')

 def test_replaced_directory_entry_rejection_closes_opened_descriptor(self):
  from smem_validator.base import Directory
  from types import SimpleNamespace
  self.file('item',b'{}');root=Directory(self.root,Budget());actual=os.stat(self.root/'item');opened=[];original_open=os.open
  def observed_open(*args,**kwargs):
   fd=original_open(*args,**kwargs);opened.append(fd);return fd
  try:
   for _ in range(4):
    with patch('os.stat',return_value=SimpleNamespace(st_mode=actual.st_mode,st_dev=actual.st_dev,st_ino=actual.st_ino+1)),patch('os.open',side_effect=observed_open):
     with self.assertRaises(Failure)as c:root.get('item')
     self.assertEqual(c.exception.code,'PATH_CHANGED')
    for fd in opened:
     with self.assertRaises(OSError):os.fstat(fd)
  finally:root.close()
