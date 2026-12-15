from model import *
import tempfile
with tempfile.TemporaryDirectory() as tmp:
    db=connect(str(Path(tmp)/'balance.db'));setup(db)
    p='physics/seed'
    hub=version(db,p,'Hub',1,{})
    keys=sorted(version(db,p,'F'+str(i),1,{}) for i in range(50000))
    kinds=['challenges','supports','inconclusive']
    result=[]
    for counts in [(1,49999,0),(49999,1,0),(40000,9999,1),(0,0,50000),(0,0,0)]:
        db.execute('delete from link')
        n=0
        for kind,num in zip(kinds,counts):
            db.executemany("insert into link values(?,?,?)",((k,hub,kind) for k in keys[n:n+num]))
            n+=num
        db.commit()
        groups=[db.execute('select a from link where b=? and kind=? order by a limit 41',(hub,k)).fetchall() for k in kinds]
        visible=[0]*3
        while sum(visible)<40:
            changed=False
            for i,g in enumerate(groups):
                if visible[i]<len(g) and sum(visible)<40:
                    visible[i]+=1;changed=True
            if not changed: break
        if sum(visible)!=min(40,sum(counts)) or any((a>0)!=(v>0) for a,v in zip(counts,visible)):raise AssertionError()
        result.append(dict(counts=counts,visible=visible,more=[len(g)>v for g,v in zip(groups,visible)]))
    print(json.dumps(result))
    db.close()
