"""Offline structural/link/translation checks; no claims of human linguistic review."""
from pathlib import Path
from html.parser import HTMLParser
from urllib.parse import urlsplit,unquote
import json,re,hashlib
R=Path(__file__).resolve().parents[1]
class Page(HTMLParser):
 def __init__(self):super().__init__();self.ids=set();self.links=[];self.lang=None;self.direction=None;self.h2=0;self.external=[]
 def handle_starttag(self,tag,attrs):
  a=dict(attrs)
  if tag=='html':self.lang=a.get('lang');self.direction=a.get('dir')
  if tag=='h2':self.h2+=1
  if 'id'in a:assert a['id']not in self.ids;self.ids.add(a['id'])
  for key in ['href','src']:
   if key in a:self.links.append(a[key])
  if tag in ['script','iframe','img','link']and any(urlsplit(a.get(k,'')).scheme in ['http','https']for k in ['src','href']):self.external.append(tag)
pages={p:Page()for p in R.rglob('*.html')}
for p,x in pages.items():x.feed(p.read_text());assert not x.external,p
checked=0
for p,x in pages.items():
 for href in x.links:
  u=urlsplit(href)
  if u.scheme or u.netloc:continue
  q=(p.parent/unquote(u.path)).resolve()if u.path else p
  assert q.is_relative_to(R.resolve())and q.is_file(),(p.relative_to(R),href)
  if u.fragment and q in pages:assert u.fragment in pages[q].ids,(p,href)
  checked+=1
bindings=json.loads((R/'docs/translations.json').read_text());assert len(bindings['translations'])==10
for row in bindings['translations']:
 p=R/'docs'/row['language']/'index.html';x=pages[p];assert x.lang==row['language'];assert x.direction==row['direction'];assert all(f'ch-{i:02}'in x.ids for i in range(1,21));assert not row['human_review']
 text=(R/'docs-source'/(row['language']+'.md')).read_bytes();assert hashlib.sha256(text).hexdigest()==row['source_sha256']
 html=p.read_text();assert '1.2300e+4'in html and 'PublicationUncertain'in html and 'sample.smemp'in html
 assert not re.search(r'\b(?:TODO_TRANSLATE|LOREM IPSUM|TRANSLATION_PENDING)\b',html)
print(json.dumps(dict(languages=10,chapters=200,pages=len(pages),links_checked=checked,external_runtime_resources=0,human_translation_review=False)))
