"""Throwaway research model, standard library only."""
import csv, hashlib, io, json, math, os, sqlite3
from pathlib import Path

def encode(o):
    return json.dumps(o,sort_keys=True,separators=(',',':'),allow_nan=False)
def digest(b):
    return hashlib.sha256(b).hexdigest()
def connect(path):
    c=sqlite3.connect(path,timeout=10)
    c.execute('pragma foreign_keys=on')
    return c
def setup(c):
    c.executescript("""
    create table blob(h text primary key, bytes blob not null);
    create table rev(id text primary key, project text, local text, n int, body text,
        unique(project,local,n));
    create table link(a text references rev, b text references rev, kind text,
        primary key(a,b,kind));
    create index inbound on link(b,kind,a);
    create table delivery(id text primary key, src text references rev, dst text, origin text,
        state text default 'pending', unique(origin,dst));
    create table task(id text primary key, delivery text unique references delivery,
        context text not null, state text default 'queued');
    create table event(seq integer primary key, subject text, value text);
    """)
    for t in ('rev','event','blob'):
        for op in ('update','delete'):
            c.execute(f"create trigger freeze_{t}_{op} before {op} on {t} begin select raise(abort,'immutable'); end")
def version(c,p,k,n,obj):
    uid=digest(encode([p,k,n,obj]).encode())
    c.execute('insert into rev values(?,?,?,?,?)',(uid,p,k,n,encode(obj)))
    return uid
def read(c,uid):
    r=c.execute('select body from rev where id=?',(uid,)).fetchone()
    if not r: raise ValueError('missing revision')
    return json.loads(r[0])
def lines(data):
    rows=list(csv.DictReader(io.StringIO(data.decode())))
    if not rows or len(set(r['id'] for r in rows))!=len(rows) or not all(r['id'] for r in rows):
        raise ValueError('missing or duplicate sample')
    return rows
def archive(c,data):
    lines(data)
    h=digest(data)
    c.execute('insert or ignore into blob values(?,?)',(h,data))
    return h
def evaluate(obj,data):
    if obj['rule']=='exp-v1' and obj.get('series') not in ('coarse','fine'):
        raise ValueError('invalid series')
    try: result=_values(obj,data)
    except (OverflowError, ZeroDivisionError, KeyError, TypeError) as e:
        raise ValueError('invalid data') from e
    if not result or any(not math.isfinite(v) for _,v in result):
        raise ValueError('invalid result')
    return result
def _values(obj,data):
    if digest(data)!=obj['artifact']: raise ValueError('wrong artifact')
    rows=lines(data)
    if obj['rule']=='exp-v1':
        if any(r['grid'] not in ('both','fine') or not math.isfinite(float(r['s'])) for r in rows):
            raise ValueError('invalid grid')
        return [(r['id'],100*(float(r['observed'])/math.exp(float(r['s']))-1))
            for r in rows if obj['series']=='fine' or r['grid']=='both']
    if obj['rule']=='budget-v1':
        return [(r['id'],float(r['latency_ms'])-float(r['limit_ms'])) for r in rows]
    raise ValueError('unknown rule')
def resolve(c,uid,sample):
    obj=read(c,uid)
    r=c.execute('select bytes from blob where h=?',(obj['artifact'],)).fetchone()
    if not r: raise ValueError('unavailable')
    rows=dict(evaluate(obj,r[0]))
    if sample not in rows: raise ValueError('absent from series')
    return rows[sample]
def offer(c,src,dst,event,topic,route=()):
    obj=read(c,src)
    if event!='finding.published' or obj.get('kind')!='finding' or obj.get('topic')!=topic: return None
    home=c.execute('select project from rev where id=?',(src,)).fetchone()[0]
    if home.split('/')[0]!=dst.split('/')[0] or dst in (home,*route):return None
    d=digest(encode([src,dst]).encode())
    c.execute('insert or ignore into delivery(id,src,dst,origin) values(?,?,?,?)',(d,src,dst,src))
    return d
def decide(c,d,choice,crash=''):
    if choice not in ('accept','dismiss'): raise ValueError('bad choice')
    with c:
        c.execute('begin immediate')
        src,dst,state=c.execute('select src,dst,state from delivery where id=?',(d,)).fetchone()
        if state!='pending' and state!=choice:raise ValueError('conflicting decision')
        if state=='pending':
            c.execute('update delivery set state=? where id=?',(choice,d))
            c.execute('insert into event(subject,value) values(?,?)',(d,choice))
            if crash=='middle':os._exit(31)
            if choice=='accept':
                f=read(c,src)
                ctx=dict(src=src,dst=dst,claim=f['claim'],sample=f['sample'])
                resolve(c,ctx['claim'],ctx['sample'])
                c.execute('insert into task(id,delivery,context) values(?,?,?)',('t'+d,d,encode(ctx)))
    if crash=='after':os._exit(32)
    return 't'+d if choice=='accept' else None
def restore(c,t):
    ctx=json.loads(c.execute('select context from task where id=?',(t,)).fetchone()[0])
    return ctx,resolve(c,ctx['claim'],ctx['sample'])
def impact(c,uid):
    return c.execute("""with recursive affected(x) as (
      select ? union select b from link join affected on a=x where kind='depends'
      ) select count(*)-1 from affected""",(uid,)).fetchone()[0]
