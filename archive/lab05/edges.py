from model import *
import tempfile, time, statistics
with tempfile.TemporaryDirectory() as tmp:
    db=connect(str(Path(tmp)/'edge.db'));setup(db)
    p='physics/seed'
    hub=version(db,p,'Hub',1,{})
    keys=sorted(version(db,p,'F'+str(i),1,{}) for i in range(50000))
    db.executemany("insert into link values(?,?,'supports')",((k,hub) for k in keys[:-1]))
    db.execute("insert into link values(?,?,'challenges')",(keys[-1],hub))
    db.commit()
    def first():return db.execute('select a,kind from link where b=? order by a limit 40',(hub,)).fetchall()
    def split():
        out=[]
        for kind in ['challenges','supports']:
            out.extend(db.execute('select a,kind from link where b=? and kind=? order by a limit ?',(hub,kind,40-len(out))).fetchall())
        return out
    def trial(fn):
        ts=[]
        for _ in range(51):
            t=time.perf_counter_ns();rows=fn();ts.append((time.perf_counter_ns()-t)/1e6)
        return dict(visible=len(rows),challenges=sum(k=='challenges' for _,k in rows),median_ms=round(statistics.median(ts[1:]),4))
    a,b=trial(first),trial(split)
    if a['challenges']!=0 or b['challenges']!=1: raise AssertionError('counterexample not reproduced')
    raw=b'id,s,observed,grid\nx,0,NaN,both\n'
    bad=dict(rule='exp-v1',artifact=digest(raw),series='fine')
    try:
        n=evaluate(bad,raw)
        invalid='missed' if not any(abs(v)>.2 for _,v in n) else 'flagged'
    except ValueError:invalid='rejected'
    print(json.dumps(dict(first=a,split=b,nonfinite=invalid),indent=2))
    db.close()
