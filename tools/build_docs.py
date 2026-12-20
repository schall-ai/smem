"""Build the static, offline handbook. Standard library only; authored input only.
No imported memory, templates, raw HTML or executable directives are evaluated.
"""
from pathlib import Path
import hashlib,html,json,re
ROOT=Path(__file__).resolve().parents[1]
E=lambda s:html.escape(s,quote=True)
H=lambda b:hashlib.sha256(b).hexdigest()
CSS='''*{box-sizing:border-box}body{margin:0;color:#182b36;background:#f5f7f8;font:17px/1.7 system-ui,sans-serif}header,main,footer{max-width:1000px;margin:auto;padding:24px}header{border-bottom:3px solid #19766f}main{background:white}h1{font-size:2.1rem;line-height:1.2}h2{font-size:1.45rem;line-height:1.4;margin-top:2.5rem;scroll-margin-top:1rem}a{color:#08665f;text-underline-offset:3px}p,li{overflow-wrap:anywhere}nav{display:flex;flex-wrap:wrap;gap:.45rem 1rem;margin:16px 0}nav a{white-space:nowrap}aside{padding:16px;border-inline-start:4px solid #19766f;background:#eef7f5}pre{direction:ltr;text-align:left;background:#102936;color:#f5fafa;padding:18px;border-radius:8px;overflow-x:auto;font:14px/1.65 ui-monospace,monospace;max-width:100%;unicode-bidi:isolate}code{font-family:ui-monospace,monospace;unicode-bidi:isolate}bdi{unicode-bidi:isolate;white-space:nowrap}table{border-collapse:collapse;display:block;max-width:100%;overflow-x:auto;font-size:.92em}td,th{padding:10px 14px;border:1px solid #d5e0e4;text-align:start}th{background:#eef3f5}footer{font-size:.85em;color:#52666f}.toc{columns:2;column-gap:2rem}.toc a{display:block;break-inside:avoid;padding:4px 0}button{font:inherit}@media(max-width:600px){header,main,footer{padding:18px}.toc{columns:1}body{font-size:16px}h1{font-size:1.7rem}}'''
COMMON='''### CLI

```sh
./bin/smem-tools --help
./bin/smem-tools --version
./bin/smem-tools capabilities
./bin/smem-tools validate json examples/hello.bundle.json
./bin/smem-tools pack json examples/hello.bundle.json sample.smemp --new
./bin/smem-tools check sample.smemp
./bin/smem-tools unpack sample.smemp json restored.json --new
python3 -I smem-validate.pyz portable-file/1 sample.smemp
```

```text
smem-tools pack json|markdown|jsonl INPUT NEW_OUTPUT --new
smem-tools check INPUT.smemp
smem-tools unpack INPUT.smemp json|markdown|jsonl NEW_OUTPUT --new
smem-tools validate json|markdown|jsonl INPUT
smem-tools convert json|markdown|jsonl INPUT json|markdown|jsonl NEW_OUTPUT --new
```

### Rust

```rust
use schall_smem_portable as sdk;
let limits = sdk::Limits::default();
let bundle = sdk::io::read("json", input.as_slice(), &limits)?;
let bytes = sdk::io::write("jsonl", &bundle, &limits)?;
let restored = sdk::io::read("jsonl", bytes.as_slice(), &limits)?;
assert_eq!(bundle, restored);
```

### JSON — fragment

```json
{"type":"decimal","value":"1.2300e+4"}
```

### Limits / limites / حدود / 限制

| Contract | objects | relations | values/nodes | bytes | seconds |
| --- | --- | --- | --- | --- | --- |
| normal CLI | 1000 | 8000 | 200000 | 64 MiB | 30 cooperative |
| exchange SDK default | 100000 | 200000 | 1000000 | 64 MiB | 120 cooperative |
| portable frame | 4096 entries | — | 1 MiB index | 64 MiB total | 30 cooperative |
| independent validator | 100000 records | 200000 refs | 1000000 | 64 MiB | 30 cooperative |

### Exit status

| CLI | Meaning |
| --- | --- |
| 0 | success |
| 2 | rejected |
| 3 | PublicationUncertain |

| Validator | Status |
| --- | --- |
| 0 | valid |
| 1 | invalid |
| 2 | unsupported |
| 3 | limit |
| 4 | io_error |
'''

def inline(s):
 s=E(s)
 if re.search(r'[\u0600-\u06ff]',s):
  # Keep technical names and versions in logical LTR order inside Arabic prose.
  s=re.sub(r'[A-Za-z0-9_.][A-Za-z0-9_./:+\\-]*(?: [A-Za-z0-9_][A-Za-z0-9_./:+\\-]*)*',lambda m:'<bdi dir="ltr">'+m[0]+'</bdi>',s)
 s=re.sub(r'`([^`]+)`',r'<code dir="ltr">\1</code>',s)
 def link(m):
  label,url=m.groups();url=html.unescape(url)
  if re.match(r'^(?:javascript|data|file):',url,re.I):raise ValueError('unsafe authored link')
  if not re.match(r'^[a-z]+:',url,re.I):url=re.sub(r'\.md(?=#|$)','.html',url)
  return '<a href="'+E(url)+'">'+label+'</a>'
 s=re.sub(r'\[([^\]]+)\]\(([^ )]+)\)',link,s)
 s=re.sub(r'\*\*([^*]+)\*\*',r'<strong>\1</strong>',s)
 return s

def render(md):
 lines=md.splitlines();out=[];i=0
 while i<len(lines):
  line=lines[i]
  if not line.strip():i+=1;continue
  if line.startswith('```'):
   lang=line[3:];buf=[];i+=1
   while i<len(lines)and not lines[i].startswith('```'):buf.append(lines[i]);i+=1
   if i==len(lines):raise ValueError('unclosed fence')
   out.append('<pre><code class="language-'+E(lang)+'">'+E('\n'.join(buf))+'</code></pre>');i+=1;continue
  m=re.match(r'^(#{1,4}) (.+)$',line)
  if m:
   level=len(m[1]);title=m[2];ch=re.match(r'^(\d\d) ',title)
   anchor='ch-'+ch[1]if level==2 and ch else 's-'+H(title.encode())[:10]
   out.append(f'<h{level} id="{anchor}">'+inline(title)+f'</h{level}>');i+=1;continue
  if line.startswith('|') and i+1<len(lines)and re.match(r'^\|[ :|\-]+\|$',lines[i+1]):
   cells=lambda s:[x.strip()for x in s.strip().strip('|').split('|')]
   out.append('<table><thead><tr>'+''.join('<th>'+inline(x)+'</th>'for x in cells(line))+'</tr></thead><tbody>');i+=2
   while i<len(lines)and lines[i].startswith('|'):out.append('<tr>'+''.join('<td>'+inline(x)+'</td>'for x in cells(lines[i]))+'</tr>');i+=1
   out.append('</tbody></table>');continue
  if re.match(r'^(?:[*-]|\d+\.) ',line):
   out.append('<ul>')
   while i<len(lines)and re.match(r'^(?:[*-]|\d+\.) ',lines[i]):out.append('<li>'+inline(re.sub(r'^(?:[*-]|\d+\.) ','',lines[i]))+'</li>');i+=1
   out.append('</ul>');continue
  buf=[line];i+=1
  while i<len(lines)and lines[i].strip()and not re.match(r'^(?:#|```|\||[*-] |\d+\. )',lines[i]):buf.append(lines[i]);i+=1
  out.append('<p>'+inline(' '.join(buf))+'</p>')
 return '\n'.join(out)

def page(title,body,lang='en',direction='ltr',nav='',css='assets/style.css'):
 return '<!doctype html><html lang="'+E(lang)+'" dir="'+direction+'"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="color-scheme" content="light"><title>'+E(title)+'</title><link rel="stylesheet" href="'+css+'"></head><body><header><p>SMEM · 0.1.0-preview.1</p>'+nav+'</header><main>'+body+'</main><footer>Apache-2.0 code · CC-BY-4.0 documentation · CC0-1.0 own synthetic data. English normative. Preview; human translation review not claimed.</footer></body></html>'

def build_api():
 # An escaped, complete source reference; no Rustdoc third-party JS/font assets.
 # Declaration links are a navigation aid, not a second Rust parser/type system.
 for crate,name in [('smem-exchange','schall_smem_exchange'),('smem-portable','schall_smem_portable')]:
  base=ROOT/'crates'/crate/'src';dest=ROOT/'docs/api'/name;dest.mkdir(parents=True,exist_ok=True);links=[]
  for src in sorted(base.rglob('*.rs')):
   rel=src.relative_to(base);out=dest/'source'/rel.with_suffix('.html');out.parent.mkdir(parents=True,exist_ok=True)
   lines=src.read_text().splitlines();decls=[(i,s.strip())for i,s in enumerate(lines,1)if re.match(r'^\s*pub(?:\([^)]*\))?\s+(?:async\s+)?(?:fn|struct|enum|trait|type|const|mod|use)\b',s)]
   listing='<pre><code>'+''.join('<span id="L'+str(i)+'">'+E(f'{i:4}  '+s)+'</span>\n'for i,s in enumerate(lines,1))+'</code></pre>'
   back='../'*len(rel.parts)+'index.html'
   # Paths from api/CRATE/source/[subdirs]/FILE.html to docs/assets.
   css='../'*(len(rel.parts)+2)+'assets/style.css'
   out.write_text(page(name+' / '+rel.as_posix(),'<h1>'+E(rel.as_posix())+'</h1>'+listing,nav='<nav><a href="'+back+'">API</a></nav>',css=css))
   href='source/'+rel.with_suffix('.html').as_posix()
   links.append('<h2>'+E(rel.as_posix())+'</h2><p><a href="'+href+'">Complete source</a></p><ul>'+''.join('<li><a href="'+href+'#L'+str(i)+'"><code>'+E(s)+'</code></a></li>'for i,s in decls)+'</ul>')
  intro='<h1>'+name+'</h1><p>Complete version-bound source API reference. Declaration links aid navigation; full signatures, type context and implementation are shown at each source location. Reexports retain the exchange crate definitions. This is not a second type checker. For conventional Rustdoc, run cargo doc --workspace --no-deps --locked --offline in the source workspace.</p><p><a href="../../index.html">Handbook</a></p>'
  (dest/'index.html').write_text(page(name,intro+''.join(links),css='../../assets/style.css'))

def build():
 build_api()
 langs=json.loads((ROOT/'docs-source/languages.json').read_text());gloss=json.loads((ROOT/'docs-source/glossary.json').read_text());docs=ROOT/'docs';(docs/'assets').mkdir(parents=True,exist_ok=True);(docs/'assets/style.css').write_text(CSS)
 rows=[];enhash=H((ROOT/'docs-source/en.md').read_bytes());ghash=H((ROOT/'docs-source/glossary.json').read_bytes())
 for l in langs:
  src=ROOT/'docs-source'/(l['id']+'.md');text=src.read_text();chapters=re.findall(r'^## (\d\d) (.+)$',text,re.M)
  assert [a for a,_ in chapters]==[f'{i:02}'for i in range(1,21)],l['id']
  # A Latin character threshold wrongly rejected complete CJK editions in D1.
  # This is only an empty/stub check; chapter/term/example checks are separate.
  assert len(text.encode('utf-8'))>=10000,l['id']
  appendix='\n\n## '+l['appendix']+'\n\n'+COMMON+'\n## '+l['glossary']+'\n\n| ID | '+l['glossary']+' |\n| --- | --- |\n'+''.join('| '+r['term']+' | '+r['translations'][l['id']]+' |\n'for r in gloss)
  target=docs/l['id'];target.mkdir(exist_ok=True);(target/'handbook.md').write_text(text+appendix)
  nav='<nav aria-label="Language">'+''.join('<a lang="'+x['id']+'" href="../'+x['id']+'/index.html">'+E(x['name'])+'</a>'for x in langs)+'</nav><nav><a href="../index.html">SMEM</a><a href="../../SPECIFICATION.html">Specification</a><a href="../api/schall_smem_portable/index.html">Rust API</a><a href="handbook.md">Markdown</a></nav>'
  toc='<div class="toc">'+''.join('<a href="#ch-'+a+'">'+a+' '+E(b)+'</a>'for a,b in chapters)+'</div>'
  (target/'index.html').write_text(page('SMEM — '+l['name'],toc+render(text+appendix),l['id'],l['dir'],nav,'../assets/style.css'))
  rows.append(dict(language=l['id'],source_sha256=H(src.read_bytes()),english_source_sha256=enhash,glossary_sha256=ghash,chapters=20,source_characters=len(text),html_sha256=H((target/'index.html').read_bytes()),direction=l['dir'],human_review=False))
 (docs/'translations.json').write_text(json.dumps(dict(format='smem.translation-binding/1',version='0.1.0-preview.1',normative_language='en',common_examples_sha256=H(COMMON.encode()),translations=rows),ensure_ascii=False,indent=2)+'\n')
 nav='<nav>'+''.join('<a href="'+l['id']+'/index.html" lang="'+l['id']+'">'+E(l['name'])+'</a>'for l in langs)+'</nav>'
 body='<h1>SMEM Portable Exchange</h1><p>0.1.0-preview.1 · Open implementation without an application, account or database.</p><aside>Portable files are plaintext. Native .smem and Import78 are unchanged. This preview does not adopt data into a native application.</aside>'+nav+'<h2>Developer references</h2><ul><li><a href="../SPECIFICATION.html">Normative profile index</a></li><li><a href="api/schall_smem_portable/index.html">Rust API</a></li><li><a href="../PILOT.html">Independent implementer pilot</a></li><li><a href="../LICENSING.html">License scope</a></li><li><a href="../qualification.json">Qualification evidence</a></li><li><a href="../publication.json">Publication state</a></li><li><a href="translations.json">Translation bindings</a></li></ul>'
 (docs/'index.html').write_text(page('SMEM documentation',body))
 targets=[p for p in (docs/'spec').glob('*.md')]+[ROOT/x for x in ['README.md','SPECIFICATION.md','LICENSING.md','PILOT.md','SECURITY.md','CONTRIBUTING.md','THIRD_PARTY.md','CHANGELOG.md']]
 for p in targets:
  css='assets/style.css'if p.parent==docs else('../../docs/assets/style.css'if p.parent==docs/'spec'else'docs/assets/style.css')
  p.with_suffix('.html').write_text(page(p.stem,render(p.read_text()),css=css))
 print(json.dumps(dict(languages=len(rows),chapters=sum(x['chapters']for x in rows),english_source_sha256=enhash)))
if __name__=='__main__':build()
