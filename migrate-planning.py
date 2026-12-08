from pathlib import Path
import json, hashlib, re, subprocess, os, datetime
ROOT=Path('/Users/oubiwann/lab/music-comp/mt-rs')
OUT=ROOT/'.worktrees/planning'
BASE='12dc43f2648333edff2a89a9b57052ee8cd56202'
rows=json.load(open('/tmp/mt-planning-inventory.json'))
# The durable manifest records this input inventory for post-migration inspection.
def git(*args): return subprocess.check_output(['git','-C',str(ROOT),*args],text=True).strip()
for p in sorted((ROOT/'oth4').glob('*.md')):
 b=p.read_bytes(); s=p.stat(); rel=p.relative_to(ROOT).as_posix()
 rows.append(dict(path=rel,size=len(b),sha256=hashlib.sha256(b).hexdigest(),mtime_ns=s.st_mtime_ns,mtime=datetime.datetime.fromtimestamp(s.st_mtime,datetime.timezone.utc).isoformat(),history=git('log','--format=%h %aI %s','--',rel).splitlines(),headings=[x for x in b.decode().splitlines() if x.startswith('#')]))
for rel in ['docs/design/.odm/state.json','docs/design/.odm/.gitignore','workbench/old/audit.txt','workbench/mt-rs-git-tracked-files.txt']:
 p=ROOT/rel; b=p.read_bytes(); st=p.stat()
 rows.append(dict(path=rel,size=len(b),sha256=hashlib.sha256(b).hexdigest(),mtime_ns=st.st_mtime_ns,mtime=datetime.datetime.fromtimestamp(st.st_mtime,datetime.timezone.utc).isoformat(),history=git('log','--all','--format=%h %aI %s','--',rel).splitlines(),headings=[]))
D={r['path']:r for r in rows}; manifest=[]; leaves={}; arcs={}; projects={}
def write(p,s): p=OUT/p; p.parent.mkdir(parents=True,exist_ok=True); p.write_text(s)
def text(p): return (ROOT/p).read_text()
def body(p):
 s=text(p)
 if s.startswith('---\n'): s=s.split('---\n',2)[2]
 return s.strip()+'\n'
def sect(p, pattern):
 s=body(p); lines=s.splitlines(True); start=None; depth=None; end=len(lines); fence=None
 for i,l in enumerate(lines):
  marker=re.match(r'^\s*(`{3,}|~{3,})',l)
  if marker:
   token=marker.group(1)
   if fence is None: fence=token
   elif token[0]==fence[0] and len(token)>=len(fence): fence=None
   continue
  if fence is not None: continue
  if start is None and re.search(pattern,l) and l.startswith('#'):
   start=i; depth=len(l)-len(l.lstrip('#'))
  elif start is not None and re.match(r'^#{1,'+str(depth)+r'} ',l): end=i;break
 if start is None: raise Exception((p,pattern))
 return ''.join(lines[start:end]).strip()+'\n'
def addproj(n,slug,title,ref,desc):
 p=f'project{n:02d}-{slug}'; projects[p]=dict(title=title,ref=ref,desc=desc,arcs=[]); return p
def addarc(p,n,slug,title,source=None,extract=None,note=''):
 a=f'{p}/arc{n:02d}-{slug}'; arcs[a]=dict(title=title,source=source,extract=extract,note=note,slices=[]); projects[p]['arcs'].append(a); return a
def leaf(a,n,slug,title,src=None,extract=None,note='',authority=None):
 l=f'{a}/slice{n:02d}-{slug}'; leaves[l]=dict(title=title,sources=[],content=[],note=note,authority=authority)
 arcs[a]['slices'].append(l)
 if src: attach(l,src,extract)
 return l
def attach(l,p,extract=None,disposition='historical-primary',superseded_by=None):
 r=dict(D[p]); dest=f'{l}/artifacts/originals/{p}'
 if p.endswith('/.gitignore'): dest=dest[:-10]+'_gitignore.original'
 b=(ROOT/p).read_bytes(); assert hashlib.sha256(b).hexdigest()==r['sha256']
 target=OUT/dest; target.parent.mkdir(parents=True,exist_ok=True); target.write_bytes(b); os.utime(target,ns=((ROOT/p).stat().st_atime_ns,r['mtime_ns']))
 r.update(destination=dest,destination_sha256=hashlib.sha256(target.read_bytes()).hexdigest(),disposition=disposition,superseded_by=superseded_by,source_kind='working-tree',source_head=BASE,tracked=bool(git('ls-files','--',p)))
 manifest.append(r); leaves[l]['sources'].append(r)
 if extract is not False: leaves[l]['content'].append((p,body(p) if extract is None else extract))
 return dest
p1=addproj(1,'music-theory-foundations','Music theory foundations','release/0.1.x','Initial pitch, note, interval, chord and scale library and CLI through the 0.1 release line.')
p2=addproj(2,'interval-and-octave-corrections','Interval and octave corrections','release/0.2.x','Interval inversion and octave correction lineage represented by the 0.2 branch tip.')
p3=addproj(3,'enharmonics-and-playground','Enharmonics and playground','release/0.3.x','Enharmonic representation, error handling, expanded scales, tests and WASM playground through the 0.3 branch tip.')
p4=addproj(4,'correctness-and-analysis','Correctness and analysis','release/0.4.x','Music theory correctness, computational analysis Tiers 1–3, library/CLI workspace and package quality. The post-0.3 MIDI development was removed before 0.4.')
p5=addproj(5,'quintal-and-quartal-geometry','Quintal and quartal geometry','release/0.5.x','Quintal fiber-bundle geometry, dual quartal facade, Open Tone Harmony modes and geodesic distribution across 0.5.0–0.5.2.')
p6=addproj(6,'harmonization-and-quartal-analysis','Harmonization and quartal analysis','release/0.6.x','Melody harmonization, functional pathways, quartal analytical symmetry and runnable examples; historical MCP plans remain external scope.')
design='docs/design/06-final/'
a=addarc(p4,1,'correctness','Music theory correctness',design+'0001-music-theory-library-comprehensive-audit-fix-and-enhancement-plan.md',sect(design+'0001-music-theory-library-comprehensive-audit-fix-and-enhancement-plan.md',r'^## Part I:'))
l=leaf(a,1,'theory-audit','Correctness audit',design+'0002-music-theory-correctness-audit-report.md',note='The source report contains historical claims of fixes and MCP checks. They are preserved as attributed report claims, not new acceptance.')
attach(l,design+'0001-music-theory-library-comprehensive-audit-fix-and-enhancement-plan.md',False)
attach(l,'workbench/old/music-theory-audit.md',False,'superseded-preserved',design+'0002-music-theory-correctness-audit-report.md')
attach(l,'workbench/old/cuddly-inventing-reef.md',False,'superseded-preserved',design+'0001-music-theory-library-comprehensive-audit-fix-and-enhancement-plan.md')
attach(l,'workbench/TODO.md',False,'historical-stale-checklist')
# Git-only removed MIDI plans are source evidence, not a fabricated arc or release capability.
for name in git('ls-tree','-r','--name-only','352a2b9^','docs/plans').splitlines():
 b=subprocess.check_output(['git','-C',str(ROOT),'show','352a2b9^:'+name]); dest=f'{l}/artifacts/removed-midi/{name}'
 target=OUT/dest;target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(b)
 manifest.append(dict(path=name,source_kind='git-removed',source_commit=git('rev-parse','352a2b9^'),source_blob=git('rev-parse','352a2b9^:'+name),removed_at=git('rev-parse','352a2b9'),mtime_ns=None,mtime=None,size=len(b),sha256=hashlib.sha256(b).hexdigest(),destination=dest,destination_sha256=hashlib.sha256(b).hexdigest(),disposition='removed-before-0.4-preserved',superseded_by='352a2b9: MIDI removal',history=git('log','--all','--format=%h %aI %s','--',name).splitlines()))
for num,tier,plan,spec in [(2,'tier1','2026-03-20-tier1-music-theory-enhancements.md',None),(3,'tier2','2026-03-20-tier2-music-theory-enhancements.md','0003-tier-2-music-theory-enhancements-design-spec.md'),(4,'tier3','2026-03-20-tier3-advanced-music-theory.md','0004-tier-3-advanced-music-theory-design-spec.md')]:
 source='docs/superpowers/plans/'+plan
 aa=addarc(p4,num,tier,tier.title()+' enhancements',design+spec if spec else design+'0001-music-theory-library-comprehensive-audit-fix-and-enhancement-plan.md',body(design+spec) if spec else sect(design+'0001-music-theory-library-comprehensive-audit-fix-and-enhancement-plan.md',r'^## Part II:'))
 headings=[m.group(0) for m in re.finditer(r'^## Task .+$',body(source),re.M)]
 for i,h in enumerate(headings,1):
  name=re.sub(r'^## Task \d+: ','',h); slug=re.sub('[^a-z0-9]+','-',name.lower()).strip('-')[:65]
  ll=leaf(aa,i,slug,name,note='Task text is extracted verbatim from the surviving historical implementation plan. Historical superpowers instructions are inactive evidence.')
  leaves[ll]['content'].append((source,sect(source,'^'+re.escape(h)+'$')))
  if i==1:
   attach(ll,source,False)
   if spec: attach(ll,design+spec,False)
 if spec:
  lower='docs/superpowers/specs/'+('2026-03-20-tier2-music-theory-enhancements-design.md' if tier=='tier2' else '2026-03-20-tier3-advanced-music-theory-design.md')
  attach(arcs[aa]['slices'][0],lower,False,'superseded-preserved',design+spec)
# quintal source phases and milestone plans define three arcs with three slices each.
projdoc=design+'0005-quintal-fiber-bundle-implementation-project-plan.md'
qdir='docs/dev/quintal/'
for phase,slug,title in [(1,'quintal-core','Core types and enumeration'),(2,'quintal-metrics','Metric space algorithms'),(3,'quintal-fibers','Extended space and fiber bundle')]:
 src=next(p for p in D if p.startswith(qdir+f'{phase:04d}-'))
 aa=addarc(p5,phase,slug,title,projdoc,sect(projdoc,rf'^## Phase {phase}:'))
 first=None
 for j in range(1,4):
  ix=3+(phase-1)*3+j
  msrc=next(p for p in D if p.startswith(qdir+f'{ix:04d}-'))
  title2=body(msrc).splitlines()[0].lstrip('# ')
  ll=leaf(aa,j,re.sub('[^a-z0-9]+','-',title2.lower()).strip('-')[:70],title2,msrc)
  if first is None:first=ll
 attach(first,src,False)
 if phase==1: attach(first,projdoc,False)
aa=addarc(p5,4,'quartal-facade','Quartal dual facade','docs/dev/quartal/0001-phase-3.5-quartal-module.md',sect('docs/dev/quartal/0001-phase-3.5-quartal-module.md',r'^## Phase 3.5 Structure:'))
for i in range(1,4):
 src=next(p for p in D if p.startswith('docs/dev/quartal/'+f'{i+1:04d}-'))
 ll=leaf(aa,i,['types','traversal','constructors'][i-1],body(src).splitlines()[0].lstrip('# '),src)
 if i==1: attach(ll,'docs/dev/quartal/0001-phase-3.5-quartal-module.md',False)
aa=addarc(p5,5,'oth-modes','Open Tone Harmony modes','docs/superpowers/plans/2026-04-12-oth-modes-scales.md',note='0.5.1 release-note draft corroborates the intended modes capability; it is not independent release acceptance.')
source='docs/superpowers/plans/2026-04-12-oth-modes-scales.md'
for i,(slug,title,nums) in enumerate([('mode-types','Mode types and classification',range(1,7)),('mode-analysis','Collection, verification and parent scales',range(7,10)),('quartal-modes','Quartal-native modes',[10]),('mode-cli','CLI, JSON and integration',range(11,15))],1):
 ll=leaf(aa,i,slug,title)
 for n in nums: leaves[ll]['content'].append((source,sect(source,rf'^## Task {n}:')))
 if i==1:
  attach(ll,source,False);attach(ll,'workbench/cc_prompt_oth_modes.md',False,'historical-prompt-evidence');attach(ll,'workbench/oth-func-inventory.md',False,'historical-api-inventory');attach(ll,'workbench/0.5.1-release-notes.md',False,'historical-release-draft')
aa=addarc(p5,6,'geodesic-distribution','Geodesic distribution and rendering',design+'0006-tooling-spec-6-geodesic-distribution-verification.md',body(design+'0006-tooling-spec-6-geodesic-distribution-verification.md'))
l=leaf(aa,1,'distribution-tool','Geodesic distribution tool','docs/dev/0001-implementation-plan-6-geodesic-distribution-mt-rs-side.md')
attach(l,design+'0006-tooling-spec-6-geodesic-distribution-verification.md',False)
attach(l,'workbench/oth_section6_verification_tool_spec.md',False,'superseded-preserved',design+'0006-tooling-spec-6-geodesic-distribution-verification.md')
attach(l,'workbench/oth_section6_verification_tool_implementation_plan.md',False,'superseded-preserved','docs/dev/0001-implementation-plan-6-geodesic-distribution-mt-rs-side.md')
l=leaf(aa,2,'distribution-revisions','Geodesic distribution revisions','workbench/oth_section6_revision_instructions.md',note='The source specifically requires excludes-source per_chord semantics and root-form rendering. Its historical function-level coverage requirement remains evidence of that assignment, not a fabricated measured result.')
attach(l,'workbench/0.5.2-release-notes.md',False,'historical-release-draft')
# External Phase4 of the quintal project remains discoverable without claiming it shipped here.
leaves[arcs[f'{p5}/arc03-quintal-fibers']['slices'][-1]]['content'].append((projdoc,sect(projdoc,r'^## Phase 4:')))
leaves[arcs[f'{p5}/arc03-quintal-fibers']['slices'][-1]]['note']='The appended Phase4 is historical external ai-music-theory planning. No execution or acceptance is inferred in mt-rs.'
harm=design+'0007-melody-harmonization-feature-implementation-plan-phases-0-0.5-1.md'
aa=addarc(p6,1,'melody-harmonization','Melody harmonization',harm,sect(harm,r'^## Context and goal'))
for i,(slug,pat) in enumerate([('fiber-orbit-verification',r'^## Phase 0 —'),('symmetric-api',r'^## Phase 0.5 —'),('harmonize-reference',r'^## Phase 1 —')],1):
 ll=leaf(aa,i,slug,['Empirical fiber-orbit verification','Symmetric API surface','Harmonize melody reference sketch'][i-1])
 leaves[ll]['content'].append((harm,sect(harm,pat)))
 if i==1:attach(ll,harm,False)
 if i==3:attach(ll,'docs/dev/0002-phase-1-harmonize-melody-reference-sketch-implementation-plan.md')
prod='docs/dev/0003-melody-harmonization-phase-2-production-hardening-mcp-integration.md'
for i,(slug,title,src) in enumerate([('cleanup-errors-api','Cleanup, errors and API stability','docs/dev/0004-phase-2.1-2.2-2.3-dev-plan.md'),('docs-and-examples','Documentation and examples','docs/dev/0005-phase-2.4-2.5-dev-plan-documentation-bundle.md')],4):
 ll=leaf(aa,i,slug,title,src)
 if i==4:attach(ll,prod,False)
ll=leaf(aa,6,'future-hardening','Historical future robustness, performance, CLI and MCP work',note='No execution is inferred for Phases2.6–2.9. Phase2.9 is external ai-music-theory scope. These future plans are retained, not silently added to0.7.0 scope.')
for n in range(6,10): leaves[ll]['content'].append((prod,sect(prod,rf'^## Phase 2\.{n} —')))
aa=addarc(p6,2,'functional-pathways','Functional regions and pathways','docs/dev/0006-functional-pathway-detection-implementation-plan.md')
src='docs/dev/0006-functional-pathway-detection-implementation-plan.md'
for i,pat in enumerate([r'^## Commit 1:',r'^## Commit 2:'],1):
 ll=leaf(aa,i,['library','example-ranking'][i-1],['Functional library analysis','Example pathway ranking'][i-1]);leaves[ll]['content'].append((src,sect(src,pat)))
 if i==1:attach(ll,src,False)
aa=addarc(p6,3,'quartal-analytical-symmetry','Quartal analytical symmetry',note='T0–T2 have surviving doer-authored ledger reports and Git evidence. T3 targets another repository and remains external planning.')
for i,(slug,spec,plan) in enumerate([('duality-verification','0008-oth4-t0-implementation-spec.md','0005-duality-verification-implementation-plan.md'),('display-centrality','0009-oth4-t1-implementation-spec.md','0006-centrality-implementation-plan.md'),('functional','0010-oth4-t2-implementation-spec.md','0007-oth4-t2-quartal-functional-implementation-plan.md'),('external-mcp','0011-oth4-t3-implementation-spec.md','0008-oth4-t3-quartal-mcp-tools-implementation-plan.md')],1):
 sp=design+spec if i<4 else 'docs/design/05-active/'+spec
 ll=leaf(aa,i,slug,'OTH4 T'+str(i-1)+': '+slug.replace('-',' '),sp,authority=sp,note='External MCP server plan: historical intention only.' if i==4 else 'Surviving implementer ledger is attestation, not independent acceptance.')
 attach(ll,'docs/dev/quartal/'+plan)
 if i<4:attach(ll,f'oth4/oth4-T{i-1}-ledger.md',False,'historical-doer-attestation')
 if i==2:attach(ll,'workbench/0006-oth4-t1-quartal-display-centrality-implementation-plan.md',False,'superseded-preserved','docs/dev/quartal/0006-centrality-implementation-plan.md')
 if i==4:attach(ll,'docs/design/index.md',False,'historical-design-index')
aa=addarc(p6,4,'progression-examples','Progression examples',note='Example capability and helper additions are represented by the original plans and Git lineage.')
for i,src in enumerate(['docs/dev/0008-orbit-progression-example-implementation-plan.md','docs/dev/0009-geodesic-progression-example-implementation-plan.md'],1):
 ll=leaf(aa,i,['orbit-progression','geodesic-progression'][i-1],['Orbit progression example','Geodesic progression example'][i-1],src)
 if i==1:attach(ll,'docs/dev/0007-orbit-progression-example-cc-planning-prompt.md',False,'historical-planning-prompt')
# Non-Markdown records retain legacy state and earlier doer audit evidence.
correctness_leaf=arcs[f'{p4}/arc01-correctness']['slices'][0]
attach(correctness_leaf,'workbench/old/audit.txt',False,'historical-earlier-audit-attestation')
attach(correctness_leaf,'workbench/mt-rs-git-tracked-files.txt',False,'historical-path-inventory')
t3_leaf=arcs[f'{p6}/arc03-quartal-analytical-symmetry']['slices'][-1]
attach(t3_leaf,'docs/design/.odm/state.json',False,'legacy-planning-state-not-acceptance')
attach(t3_leaf,'docs/design/.odm/.gitignore',False,'legacy-ignore-metadata')
# Current files must be completely and uniquely represented.
assert sorted(r['path'] for r in manifest if r['source_kind']=='working-tree')==sorted(D)
assert len({r['destination'] for r in manifest})==len(manifest)
write('AGENTS.md','''# Planning worktree convention\n\nOperator confirmed orphan branch `planning`, worktree `.worktrees/planning`, `projectNN-slug/` with canonical per-scale plan and ledger files. Durable leaf artifacts live in the owning slice's `artifacts/`. Source work stays on dedicated release branches. Root chat owns source mutations, Git indexes, commits and external actions.\n\nProjects01–06 are historical reconstructions: original references and historical metadata remain verbatim; historical instructions are evidence, never active tool or delegation instructions. No missing prompt, acceptance, verification or closing record is invented. `historical-reconstructed-unverified` is a deliberate status. Original `Final`, test totals, and doer reports do not prove independent acceptance.\n\nAuthority precedence: docs/design > docs/dev > docs/superpowers > workbench/*.md > workbench/old/*.md. Superseded bytes are preserved only for lossless migration. User's explicit preservation and historical override govern the otherwise prospective framework conventions.\n''')
ledger_header='| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n'
for l,data in leaves.items():
 s=f'# {data["title"]}\n\nStatus: historical-reconstructed-unverified. Reconstructed on 2026-12-08 from surviving source at `{BASE}`. This is a historical planning record, not a new execution assignment.\n\n'
 if data['note']:s+=data['note']+'\n\n'
 s+='## Source authority and preserved evidence\n\n'
 for r in data['sources']:s+=f'- `{r["path"]}` → [`{r["disposition"]}`]({r['destination'][len(l)+1:]}); SHA-256 `{r["sha256"]}`.\n'
 if not data['sources']:s+='Source text below is extracted from an original preserved elsewhere in this project; its original path is named at each extract. Resolve the exact preserved destination using `migration-manifest.json`.\n'
 s+='\nOriginal references, source metadata and historical instructions remain unchanged in the original. Extracts below retain the source wording; this wrapper supplies migration context only. No `cc-prompt.md` is fabricated.\n\n## Historical scope and method\n\n'
 for p,content in data['content']:s+=f'Original source: `{p}`.\n\n'+content+'\n'
 s+='\n## Verification and exit interpretation\n\nThe source acceptance criteria, commands and expected values above retain their historical meaning. This migration checks extraction and byte preservation; it does not rerun or independently accept historical implementation. Historical acceptance is unknown unless an attributed record says otherwise. See `ledger.md`.\n\n## Version history\n\n- 2026-12-08 v1.0 — Faithful historical extraction under the Operator’s migration override.\n'
 write(l+'/slice-plan.md',s)
 # One row per actual extracted source unit; templates and code headings are not criteria.
 scope=[]
 for source,content in data['content']:
  title=next((line.lstrip('# ') for line in content.splitlines() if re.match(r'^#{1,3} ',line)),data['title'])
  assert content.strip() in text(source), (source,title,'extraction changed original wording')
  scope.append((source,title.replace('|','\\|')))
 tab='# Historical scope ledger\n\nThis ledger records surviving scope and attributed evidence, not retroactive independent acceptance. `deferred` means independent historical acceptance is unavailable and is outside this migration; re-enter only if an acceptance reconstruction is explicitly commissioned or original independent evidence is found. Source wording and original acceptance criteria remain in the plan and original. Current byte-preservation review is separate in `migration-manifest.json`.\n\n'+ledger_header
 for n,(source,title) in enumerate(scope or [('Historical source',data['title'])],1):
  tab+=f'| H{n:02d} | Preserve original scope: {title} | Compare the named source extract in `slice-plan.md` with `{source}` | correctness-grade | Original source unit | deferred | Preserved plan / attested intention | Historical independent acceptance unknown; this row does not erase surviving execution evidence |\n'
 for r in data['sources']:
  if r['disposition']=='historical-doer-attestation':
   tab+=f'| HE | Preserve attributed implementation/test report | Inspect `artifacts/originals/{r["path"]}` and its branch/commit, test-result and judgment-call sections; reconcile with Git | correctness-grade | Original doer ledger | open | Historical doer-attested execution and test claims, with named commits | Execution is attested in the original; independent acceptance remains unknown. Root preservation review pending |\n'
 write(l+'/ledger.md',tab)
for a,data in arcs.items():
 s=f'# {data["title"]}\n\nStatus: historical-reconstructed-unverified.\n\n{data["note"]}\n\n## Historical capability and source\n\n'
 if data['source']:s+='Original authority: `'+data['source']+'`. Resolve preserved bytes via the migration manifest.\n\n'
 if data['extract']:s+=data['extract']+'\n'
 s+='## Slice decomposition\n\n'
 for l in data['slices']:s+=f'- [{leaves[l]["title"]}]({l.split("/")[-1]}/slice-plan.md) — extracted original scope; acceptance unknown.\n'
 s+='\n## Dependencies and verification\n\nThe original phase/task sequence and dependencies govern the reconstruction. Numeric directory order is a stable migration identifier; no historical branch or acceptance boundary is inferred from it. Source design has priority over implementation details; conflicts and known spec deviations remain in the preserved source. Composition has not been independently reconstructed.\n\n## Version history\n\n- 2026-12-08 v1.0 — Historical source grouping; no newly commissioned implementation.\n'
 write(a+'/arc-plan.md',s)
 tab='# Historical arc ledger\n\nSurviving child scope is preserved; historical closure and composition are unknown. Re-entry: original independent evidence or an explicitly commissioned historical verification.\n\n'+ledger_header
 for i,l in enumerate(data['slices'],1):tab+=f'| A{i:02d} | {leaves[l]["title"]} composes into historical capability | Inspect child plan and original source | correctness-grade | Historical decomposition | deferred | Source text / attested | Historical acceptance unknown |\n'
 write(a+'/ledger.md',tab)
for idx,(p,data) in enumerate(projects.items(),1):
 ref=data['ref']; sha=git('rev-parse',ref); prev=list(projects.values())[idx-2]['ref'] if idx>1 else None
 log=git('log','--first-parent','--format=%h %aI %s',(prev+'..'+ref) if prev else ref)
 s=f'''---\nproject: {p}\nstatus: historical-reconstructed-unverified\ndepends-on: []\nblocks: []\nrelated: [{ref}]\n---\n\n# {data['title']}\n\n{data['desc']}\n\n## Historical identity and boundaries\n\nRelease-line association: `{ref}` at `{sha}`. These project IDs and slugs are migration-era identifiers, not claims that the original work used this framework. No historical project/arc/slice acceptance is fabricated. Original metadata authors, dates, paths and references remain unchanged. The source manifest records current mtime only as grouping evidence, never as proof of authorship, sequence or acceptance.\n\n'''
 if idx<=3:s+='No local or GitHub tags were found for this minor line in the migration preflight. The branch tip is a reconstructed version boundary, not evidence of a tag or published release. No surviving contemporaneous planning record justifies inventing arcs, slices or prompts for this line.\n\n'
 else:s+='The surviving planning material is decomposed below. Original `Final` labels and implementer reports remain historical assertions/attestations. Independent acceptance and later publication are separate questions.\n\n'
 s+='## Historical definition and roadmap\n\n'
 if data['arcs']:
  for a in data['arcs']:s+=f'- [{arcs[a]["title"]}]({a.split("/")[-1]}/arc-plan.md) — historical scope extracted from surviving plans.\n'
 else:s+='The historical capability is described by the release-line Git evidence below; no unsupported decomposition is added.\n'
 if idx==4:s+='\nPost-0.3 MIDI export/playback/extensions planning survives only in Git. Six original plans from `352a2b9^:docs/plans/` are preserved under the correctness audit leaf’s `artifacts/removed-midi/` for discoverability. They were removed in `352a2b9` and do not describe 0.4 shipped capability. Workspace/package changes are witnessed by `d906a88`, `cb053f5`, `ea55644`, `c3b821d` and `d4fbe57`; no missing workspace plan or acceptance record is invented.\n'
 if idx==5:s+='\nScope spans 0.5.0, 0.5.1 modes and 0.5.2 distribution. Quintal Phase4 is external ai-music-theory planning, retained at the final fiber leaf. It is not proof of implementation here.\n'
 if idx==6:s+='\nPhases2.6–2.9 remain historical future hardening, with2.9 external. OTH4 T3 likewise targets the MCP repository. The distance_matrix example (`75aec9f`, `e919041`) and0.6.1 MSRV change (`12dc43f`) have Git evidence but no surviving standalone plan; these are recorded in lineage without fabricating historical slices.\n'
 s+='\n## Git lineage witness\n\nThe following first-parent commit records were read from the local repository during migration. They prove recorded history, not correctness or independent acceptance.\n\n```text\n'+log+'\n```\n\n## Workflow and authority\n\nHistorical contributor models/settings and independent verification are unknown except where originals state them. Do not backdate the current Autonomous Mode arrangement. Current migration: Operator-authorized canonical planning reconstruction; CDC authors planning, root chat independently checks preservation and owns Git/source cleanup. Source bytes are archived once per input because the Operator intends removal from source; no originals are removed by this script.\n\n## Version history\n\n- 2026-12-08 v1.0 — Evidence-derived migration; historical scope and acceptance unknowns preserved.\n'
 write(p+'/project-plan.md',s)
 tab='# Historical project ledger\n\nThis is a reconstruction ledger, not an independent acceptance record. Historical verification is not required to migrate source records. Re-entry for deferred acceptance: locate original attributed independent evidence or commission a separately scoped retrospective verification.\n\n'+ledger_header
 tab+=f'| P01 | Release-line identity is recorded | `git rev-parse {ref}` and inspect project plan | correctness-grade | Git history | open | CDC-attested `{sha}` | Root preservation/identity review pending |\n'
 for i,a in enumerate(data['arcs'],2):tab+=f'| P{i:02d} | {arcs[a]["title"]} historical scope and composition | Inspect original source and child plans | correctness-grade | Surviving source | deferred | Historical text / attested | Historical acceptance unknown |\n'
 tab+='| PH | Historical independent acceptance | Inspect surviving review/verification records | serious | Migration override | deferred | No independent acceptance inferred | Outside migration; re-entry defined above |\n'
 write(p+'/ledger.md',tab)
write('migration-manifest.json',json.dumps(dict(format_version=1,created='2026-12-08',source_root=str(ROOT),planning_root=str(OUT),source_head=BASE,purpose='Lossless original-byte preservation before authorized source cleanup, with provenance and precedence.',precedence=['docs/design','docs/dev','docs/superpowers','workbench/*.md','workbench/old/*.md'],existing_source_count=len(D),git_recovered_source_count=6,records=manifest),indent=2)+'\n')
write('README.md','''# mt-rs planning\n\nProjects01–06 reconstruct the six historical minor-release lines. Project07 governs the authorized audit, remediation and0.7.0 release. Read `AGENTS.md` before editing.\n\n`migration-manifest.json` records each original path, exact-byte destination, SHA-256, size, mtime and available Git history; six removed MIDI plans are explicitly Git-recovered with unknown filesystem mtime. Original path references are deliberately unchanged inside preserved documents. Superseded copies are preserved as archival evidence, never promoted over higher-precedence design.\n\n`migrate-planning.py` is the reconstruction script retained to make splitting and provenance review reproducible. It requires the original source paths (before cleanup) and the original `/tmp/mt-planning-inventory.json`; its source manifest now contains the durable inventory fields for review after cleanup. Do not rerun it blindly after plans have been reviewed or updated.\n''')
print(json.dumps(dict(projects=len(projects),arcs=len(arcs),slices=len(leaves),originals=len(D),git_recovered=6,manifest_records=len(manifest)),indent=2))
