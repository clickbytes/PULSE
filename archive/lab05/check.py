from model import *
import sys,tempfile,subprocess,concurrent.futures,statistics,time,random,platform

if len(sys.argv)>1:
    path,d,crash=sys.argv[1:]
    db=connect(path)
    if crash=='restore':
        print(encode(restore(db,'t'+d)))
    else: decide(db,d,'accept',crash)
    sys.exit()

checks={}
def test(k,v):
    if not v:raise AssertionError(k)
    checks[k]=True
def refused(fn):
    try:fn()
    except (ValueError,sqlite3.IntegrityError):return True
    return False
def scalar(q,*args):return db.execute(q,args).fetchone()[0]
def do(i):
    x=connect(path)
    try:return decide(x,d,'accept')
    finally:x.close()
def child(op):
    return subprocess.run([sys.executable,'-B',__file__,path,d,op],capture_output=True,check=False)
def bench(n):
    start=time.perf_counter()
    keys=[version(db,'bench/p'+str(i%500),'N'+str(i),1,{}) for i in range(n)]
    db.executemany('insert into link values(?,?,?)',((k,keys[(i+j)%n],'depends') for i,k in enumerate(keys) for j in (1,7,23)))
    db.commit()
    elapsed=time.perf_counter()-start
    def measure(f,t):
        vals=[]
        for i in range(t):
            begin=time.perf_counter_ns()
            if f(keys[(i*131)%n])!=(3 if t==500 else n-1):raise AssertionError('bench')
            vals.append((time.perf_counter_ns()-begin)/1e6)
        return [round(statistics.median(vals),3),round(sorted(vals)[math.ceil(.95*t)-1],3)]
    return dict(nodes=n,edges=n*3,write_sec=round(elapsed,3),one_hop_ms=measure(lambda u:scalar('select count(*) from link where a=?',u),500),closure_ms=measure(lambda u:impact(db,u),20))

base=Path(__file__).parent
with tempfile.TemporaryDirectory() as tmp:
    path=str(Path(tmp)/'demo.db')
    db=connect(path);setup(db)
    p='physics/seed';dest='physics/seed-g'
    raw=(base/'seed.csv').read_bytes()
    old=dict(artifact=archive(db,raw),series='coarse',rule='exp-v1',scope='nine grid points',limit_pct=.2)
    a=version(db,p,'C-017',1,old)
    fine={**old,'series':'fine','scope':'interval'}
    b=version(db,p,'C-017',2,fine)
    other=dict(artifact=archive(db,(base/'synapse.csv').read_bytes()),rule='budget-v1',limit_ms_over=0)
    z=version(db,'systems/synapse','C-017',2,other)
    test('01 coarse',len(evaluate(old,raw))==9 and abs(max(abs(x) for k,x in evaluate(old,raw))-.16)<1e-10)
    test('02 refined',[k for k,x in evaluate(fine,raw) if abs(x)>.2]==['S013'])
    test('03 absent',refused(lambda:resolve(db,a,'S013')))
    test('04 isolated IDs',resolve(db,z,'S013')==-1 and resolve(db,z,'S002')==4 and b!=z)
    test('05 duplicate sample',refused(lambda:archive(db,raw+raw.splitlines()[1]+b'\n')))
    test('06 tamper',refused(lambda:evaluate(fine,raw+b' ')))
    test('07 immutable',refused(lambda:db.execute("update rev set body='{}' where id=?",(b,))))
    f=version(db,p,'F-057',1,dict(kind='finding',topic='fit',sample='S013',claim=b))
    db.executemany('insert into link values(?,?,?)',[(f,b,'challenges'),(f,b,'derived'),(f,a,'outside_scope')])
    test('08 relation types',scalar('select count(*) from link where a=? and b=?',f,b)==2)
    test('09 unrelated',offer(db,f,dest,'task.finished','fit') is None and offer(db,f,dest,'finding.published','noise') is None)
    def prop(dst,route=()):return offer(db,f,dst,'finding.published','fit',route)
    test('10 other lab',prop('systems/synapse') is None)
    test('11 route',prop(dest,(dest,)) is None)
    d=prop(dest)
    test('12 redelivery',d==prop(dest) and scalar('select count(*) from delivery')==1)
    db.commit()
    test('13 crash before commit',child('middle').returncode==31 and scalar('select state from delivery')=='pending' and scalar('select count(*) from task')==0 and scalar('select count(*) from event')==0)
    test('14 crash after commit',child('after').returncode==32 and scalar('select count(*) from task')==1)
    t=decide(db,d,'accept')
    test('15 retry',scalar('select count(*) from task')==1 and scalar('select count(*) from event')==1)
    test('16 conflict',refused(lambda:decide(db,d,'dismiss')))
    data=raw.splitlines()
    def pack(rows):return b'\n'.join([data[0],*rows])+b'\n'
    rng=random.Random(5);rows=data[1:];passed=0
    for _ in range(100):
        rng.shuffle(rows);data2=pack(rows)
        if [k for k,x in evaluate({**fine,'artifact':digest(data2)},data2) if abs(x)>.2]==['S013']:passed+=1
    test('17 reorder',passed==100)
    moved=raw.decode().splitlines()
    for i in (4,14):
        parts=moved[i].split(',');parts[2]=str(math.exp(float(parts[1]))*(1.004 if i==4 else 1));moved[i]=','.join(parts)
    fresh=('\n'.join(moved)+'\n').encode()
    c=version(db,p,'C-017',3,{**fine,'artifact':archive(db,fresh)})
    test('18 changed input',abs(resolve(db,c,'S013'))<1e-9 and resolve(db,c,'S003')>.2)
    db.commit()
    out=child('restore');ctx,val=json.loads(out.stdout)
    test('19 new process',out.returncode==0 and ctx['claim']==b and abs(val-.34)<1e-10)
    d2=prop('physics/matter');db.commit()
    test('20 dismiss',decide(db,d2,'dismiss') is None and scalar('select state from delivery where id=?',d2)=='dismiss' and scalar('select count(*) from task')==1)
    d=prop('physics/aved');db.commit()
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        ids=list(pool.map(do,range(32)))
    test('21 concurrent',len(set(ids))==1 and scalar('select count(*) from task where delivery=?',d)==1 and scalar('select count(*) from event where subject=?',d)==1)
    test('22 unchanged findings',scalar("select count(*) from rev where local like 'F-%'")==1)
    db.close()
    metrics=[]
    for n in (1000,10000,50000):
        db=connect(str(Path(tmp)/str(n)));setup(db);metrics.append(bench(n));db.close()
    print(json.dumps(dict(system=platform.system(),python=platform.python_version(),sqlite=sqlite3.sqlite_version,checks=checks,metrics=metrics),indent=2))
