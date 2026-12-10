import pathlib,re,subprocess,csv,collections,json
out=pathlib.Path('/tmp/mt-rs-manual-geometry-author');pin='e0d50766ee8ab73ee9eb4afc6329c4f6ee227b4d'
paths=subprocess.check_output(['git','ls-tree','-r','--name-only',pin],text=True).splitlines()
text={p:subprocess.check_output(['git','show',pin+':'+p],text=True) for p in paths if p.endswith(('.rs','.md'))}
exports=set()
for module in ('quintal','quartal'):
 body=text['crates/mt/src/'+module+'/mod.rs']
 for group in re.findall(r'pub use [^;]+;',body,re.S):
  exports.update(re.findall(r'\b[A-Za-z_][A-Za-z_0-9]*\b',group))
exports-=set('pub use crate self super quintal quartal voice_leading base_space centrality constructors display distance duality error fiber functional geodesics group modes orbit stack types verification interval voicing conversion'.split())
exports.add('min_voiced_chord_l1')
owner=lambda p:'/src/quintal/' in p or '/src/quartal/' in p
# Scoped import names are retained even if the same spelling elsewhere is ambiguous.
rows=[];status=[]
for p,body in text.items():
 imported=set()
 for match in re.finditer(r'(?:use|pub use)\s+(?:music_comp_mt|theory|crate)::(?:quintal|quartal)::\{([^}]+)\}',body,re.S):
  imported.update(re.findall(r'\b[A-Za-z_][A-Za-z_0-9]*\b',match[1]))
 for match in re.finditer(r'(?:use|pub use)\s+(?:music_comp_mt|theory|crate)::(?:quintal|quartal)::([A-Za-z_][A-Za-z_0-9]*)\s*;',body):imported.add(match[1])
 if owner(p): chosen=exports
 else: chosen=imported|{'min_voiced_chord_l1'}
 names=re.compile(r'\b(?:'+'|'.join(sorted(chosen,key=len,reverse=True))+r')\b')
 hits=0
 for n,line in enumerate(body.splitlines(),1):
  lit=bool(re.search(r'\b(?:quintal|quartal)::',line))
  symbols=sorted(set(names.findall(line)))
  if not lit and not symbols:continue
  hits+=1
  stripped=line.strip()
  if stripped.startswith(('//','*')):kind='comment/doc; no executable-call claim'
  elif re.match(r'(?:pub\s+)?use\b',stripped):kind='import/reexport'
  elif re.search(r'\b(?:pub\s+)?(?:fn|struct|enum|impl)\b',line):kind='definition/signature'
  else:kind='scoped executable/reference; inspect context for call versus value'
  rows.append((p,n,kind,','.join(symbols),line))
 status.append((p,hits,'topic owner' if owner(p) else ('scoped caller/reference' if hits else 'no scoped match')))
with (out/'refined-query-rows.tsv').open('w') as f:
 w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(['path','line','classification','scoped_symbols','text']);w.writerows(rows)
with (out/'refined-query-paths.tsv').open('w') as f:
 w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(['path','matching_rows','classification']);w.writerows(status)
print('scanned',len(text),'rs/md from',len(paths),'tracked; refined rows',len(rows),'paths',sum(n>0 for _,n,_ in status),'exports',len(exports))
for p,h,c in status:
 if h and not owner(p):print(p,h)
# Preserve a per-broad-row exact disposition into exhaustive groups, not an audit verdict.
broad=list(csv.DictReader((out/'query-rows.tsv').open(),delimiter='\t'))
refkeys={(p,str(n)) for p,n,*_ in rows}
with (out/'broad-row-dispositions.tsv').open('w') as f:
 w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(['path','line','disposition'])
 for r in broad:
  disposition='retained in scoped projection' if (r['path'],r['line']) in refkeys else 'excluded lexical-only/other API; no scoped topic symbol or namespace at this row'
  w.writerow([r['path'],r['line'],disposition])
print('broad partition',collections.Counter('retained' if (r['path'],r['line'])in refkeys else 'excluded' for r in broad))
(out/'query-counts.json').write_text(json.dumps({'pin':pin,'tracked':len(paths),'rs_md_scanned':len(text),'broad_rows':len(broad),'broad_paths':len(set(r['path']for r in broad)),'refined_rows':len(rows),'refined_paths':sum(n>0 for _,n,_ in status),'export_identifiers':sorted(exports),'broad_retained':sum((r['path'],r['line']) in refkeys for r in broad)},indent=2)+'\n')
