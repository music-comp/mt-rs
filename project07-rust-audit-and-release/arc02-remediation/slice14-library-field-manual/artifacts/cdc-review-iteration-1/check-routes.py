import json,re,urllib.parse
from pathlib import Path
from run_native import OUT,SOURCE
manual=sorted((SOURCE/'docs/skills/library').rglob('*.md'));links=[];bad=[]
def slugs(p):
 values=[];counts={}
 for l in p.read_text().splitlines():
  if re.match('^#{1,6} ',l):
   v=re.sub(r'[^\w\- ]','',l.lstrip('# ').lower()).replace(' ','-');n=counts.get(v,0);counts[v]=n+1;values.append(v+('-'+str(n) if n else ''))
 return values
for p in manual+[SOURCE/'README.md',SOURCE/'CLAUDE.md']:
 for n,l in enumerate(p.read_text().splitlines(),1):
  for m in re.finditer(r'(?<!!)\[[^\]]+\]\(([^)]+)\)',l):
   url=m[1]
   if '://' in url or url.startswith('mailto:'):continue
   parsed=urllib.parse.urlsplit(url);target=(p.parent/urllib.parse.unquote(parsed.path)).resolve() if parsed.path else p
   ok=target.exists();anchor=urllib.parse.unquote(parsed.fragment)
   if ok and anchor:
    line_anchor=re.fullmatch(r'L(\d+)(?:-L(\d+))?',anchor)
    if line_anchor:ok=1<=int(line_anchor[1])<=int(line_anchor[2] or line_anchor[1])<=len(target.read_text().splitlines())
    else:ok=target.suffix=='.md' and anchor in slugs(target)
   r={'source':str(p.relative_to(SOURCE)),'line':n,'target':url,'exists_and_anchor':ok};links.append(r)
   if not ok:bad.append(r)
modules=re.findall(r'^pub mod (\w+);',(SOURCE/'crates/mt/src/lib.rs').read_text(),re.M);assert len(modules)==14
orientation=(SOURCE/'docs/skills/library/guides/01-orientation.md').read_text()
assert all('`'+m+'`' in orientation for m in modules)
router=(SOURCE/'docs/skills/library/SKILL.md').read_text();assert all(x.name in router for x in manual if x.name!='SKILL.md')
(OUT/'local-routes.json').write_text(json.dumps({'manual_files':len(manual),'links':links,'bad':bad,'public_modules':modules,'module_routes':True},indent=2)+'\n');print(len(manual),len(links),'links',len(bad),'bad',modules)
