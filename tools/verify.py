"""Offline baseline checks for the original PULSE handoff. No external dependencies."""
import csv,hashlib,json,math,re,sys
from pathlib import Path
root=Path(__file__).resolve().parents[1]
def check(ok,why):
    if not ok: raise ValueError(why)
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def load(p):return json.loads(p.read_text(encoding='utf8'))
changed=[]
entries=(root/'SHA256SUMS').read_text(encoding='utf8').splitlines()
for line in entries:
    h,n=line.split('  ',1)
    p=root/n
    if not p.is_file() or digest(p)!=h:changed.append(n)
if changed:
    print('Changed since handoff:',changed)
    check('--original' not in sys.argv and not any(n.startswith(('prototypes/','fixtures/','archive/')) for n in changed),'baseline differs')
print('Inventory:',len(entries),'entries,',len(changed),'changes')
for f in [root/'START.html',*root.glob('*.md'),*(root/'docs').glob('*.md'),root/'archive/README.md']:
    for link in re.findall(r'(?:href="|\]\()([^"\s)]+)',f.read_text(encoding='utf8')):
        if not link.startswith(('https:','http:','#')):
            check((f.parent/link.split('#')[0]).exists(),str(f)+' broken link '+link)
for case in ('seed','synapse'):
    d=root/'fixtures'/case
    m=load(d/'manifest.json')
    oracle=load(d/'expected.json')
    src=d/m['dataset']['file']
    check(digest(src)==m['dataset']['sha256'],'digest')
    with src.open(encoding='utf8',newline='') as f:raw=list(csv.DictReader(f))
    rows={r['id']:r for r in raw}
    check(len(raw)==len(rows) and set(rows)==set(m['dataset']['required_ids']),'identity')
    check(set(m['views'])==set(oracle),'views')
    for view,keys in m['views'].items():
        values={}; expected=oracle[view]
        for k in keys:
            r=rows[k]
            if m['rule']=='exp-v1':
                x=float(r['s']);y=float(r['observed'])
                check(math.isfinite(x) and math.isfinite(y),'finite')
                check(view!='coarse' or r['grid']=='both','series')
                values[k]=100*(y/math.exp(x)-1)
            elif m['rule']=='budget-v1':
                values[k]=float(r['latency_ms'])-float(r['limit_ms'])
            else:raise ValueError('rule')
        check(all(map(math.isfinite,values.values())),'finite result')
        check(len(values)==len(keys)==expected['count'],'count')
        bad=[k for k,v in values.items() if (abs(v) if m['comparison']=='absolute' else v)>m['threshold']]
        check(sorted(bad)==sorted(expected['exceeds']),'exceedances')
        if 'maximum_abs' in expected:check(abs(max(map(abs,values.values()))-expected['maximum_abs'])<1e-9,'max')
        for k,v in expected.get('sample',{}).items():check(abs(values[k]-v)<1e-9,'sample')
        print(case,view,len(keys),'exceeds',bad)
check(len(load(root/'fixtures/seed/history.json')['milestones'])==8,'history')
print('PASS: baseline examples and local documentation links')
