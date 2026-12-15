from model import *
import tempfile,statistics,time
with tempfile.TemporaryDirectory() as tmp:
    db=connect(str(Path(tmp)/'hub.db'));setup(db)
    p='physics/seed'
    hub=version(db,p,'Hub',1,{})
    keys=[version(db,p,'F'+str(i),1,dict(title='Observation '+str(i),kind='finding')) for i in range(50000)]
    db.executemany("insert into link values(?,?,'depends')",((hub,k) for k in keys))
    db.commit()
    sql="select b,body from link join rev on b=id where a=? and kind='depends' order by b"
    def bench(limit):
        lat=[];q=sql+(' limit '+str(limit) if limit else '')
        for i in range(21):
            t=time.perf_counter_ns()
            payload=encode([(uid,json.loads(body)['title']) for uid,body in db.execute(q,(hub,))])
            if i:lat.append((time.perf_counter_ns()-t)/1e6)
        return {'median_ms':round(statistics.median(lat),3),'p95_ms':round(sorted(lat)[18],3),'bytes':len(payload.encode())}
    print(json.dumps({'all':bench(0),'first_40':bench(40),'plan':db.execute('explain query plan '+sql+' limit 40',(hub,)).fetchall()},indent=2))
    db.close()
