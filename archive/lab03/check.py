"""Offline R03. Synthetic single-authority streams. Python 3.10+, stdlib only."""
from baseline import Model, run
from itertools import permutations
from dataclasses import dataclass
import json

@dataclass(frozen=True)
class Snapshot:
    scope: tuple
    revision: int
    check: str
    run: str
    turn: str
    pending: tuple
    # Alert history is intentionally outside this current-state view.

def view(model, rev, scope=('project-A','session-1','epoch-1')):
    return Snapshot(scope, rev, model.check, model.run, model.turn, tuple(sorted(model.pending)))

class Reader:
    def __init__(self, initial):
        self.current=initial
    def accept(self, value):
        if value.scope!=self.current.scope or value.revision<=self.current.revision:
            return False
        self.current=value
        return True

class Ordered:
    def __init__(self):
        self.model=Model()
        self.waiting={}
        self.next_id=1
    def receive(self, seq, event):
        if seq>=self.next_id:
            self.waiting[seq]=event
        while self.next_id in self.waiting:
            self.model.apply(self.waiting.pop(self.next_id))
            self.next_id+=1

def trial(name, events, deliveries, want):
    source=Model()
    states=[view(source,0)]
    for i,e in enumerate(events,1):
        source.apply(e)
        states.append(view(source,i))
    if actual(states[-1])!=want: raise RuntimeError("Bad fixture")
    stats=dict(orders=0,raw_wrong=0,raw_false_pass=0,raw_phantom_question=0,
               ordered_wrong=0,snapshot_wrong=0,snapshot_bad_prefix=0)
    example=None
    for order in sorted(set(permutations(deliveries))):
        raw=Model()
        reader=Reader(states[0])
        high=0
        ordered=Ordered()
        for seq in order:
            raw.apply(events[seq-1])
            ordered.receive(seq,events[seq-1])
            reader.accept(states[seq])
            high=max(high,seq)
            if reader.current!=states[high]: stats['snapshot_bad_prefix']+=1
        stats['orders']+=1
        got=actual(view(raw,0))
        if got!=want:
            stats['raw_wrong']+=1
            if example is None: example=dict(order=order,got=got)
        if got['check']=='pass' and want['check']!='pass': stats['raw_false_pass']+=1
        if set(got['pending'])-set(want['pending']): stats['raw_phantom_question']+=1
        if actual(view(ordered.model,0))!=want: stats['ordered_wrong']+=1
        if actual(reader.current)!=want: stats['snapshot_wrong']+=1
    return dict(name=name,events=events,delivery_indices=deliveries,want=want,stats=stats,example=example)

def actual(s):
    return dict(check=s.check,run=s.run,turn=s.turn,pending=list(s.pending))

def expected(check='not_run',run='',turn='running',pending=()):
    return dict(check=check,run=run,turn=turn,pending=list(pending))

def main():
    old=run()
    tests=[
        trial('Old success, newer failure',['start a','finish a pass','start b','finish b fail'],
              [1,2,3,4,1,2],expected('fail','b')),
        trial('Duplicate across resync',['open r','gap','resync running'],
              [1,2,3,1],expected()),
        trial('Two requests, one resolved',['open r','open s','resolve r'],
              [1,2,3,1],expected(pending=['s'])),
        trial('Edit invalidates verified inputs',['start a','finish a pass','change B'],
              [1,2,3,1],expected('stale','a')),
        trial('Old snapshot after interruption',['resync running','open r','end interrupted'],
              [1,2,3,1],expected(turn='interrupted'))]
    # Explicit counterexamples for where the snapshot approach does NOT work.
    m=Model(); c=Reader(view(m,0)); m.apply('open q'); c.accept(view(m,1))
    m.apply('resolve q'); last=view(m,2)
    lost_final=(c.current.pending!=last.pending)
    c.accept(last)
    after_sync=(c.current==last)
    alien_rejected=not c.accept(view(m,100,('project-A','session-1','epoch-0')))
    m=Model(); late=Reader(view(m,0))
    for i,op in enumerate(['start a','finish a pass','start b','finish b fail','start a','finish a pass'],1):
        m.apply(op); late.accept(view(m,i))
    poisoned=(late.current.check=='pass' and late.current.run=='a')
    # A UI seeing only the final state cannot count short-lived events.
    fresh=Reader(view(Model(),0)); fresh.accept(last)
    no_history=(fresh.current.pending==())
    # Drop a middle event. Ordered stream stalls, complete final state can skip it.
    queue=Ordered()
    queue.receive(1,'open q')
    queue.receive(3,'end interrupted')
    source=Model()
    for op in ('open q','resolve q','end interrupted'): source.apply(op)
    after_gap=Reader(view(Model(),0)); after_gap.accept(view(source,3))
    skipped_middle=queue.model.pending=={'q'} and after_gap.current.turn=='interrupted' and not after_gap.current.pending
    queue.receive(2,'resolve q')
    replay_ok=view(queue.model,3)==after_gap.current
    controls={'replay_restores_delta_reader':replay_ok,'middle_gap_requires_replay_for_deltas':skipped_middle,'lost_final_stays_stale':lost_final,'resync_repairs':after_sync,
              'wrong_epoch_rejected':alien_rejected,'upstream_duplicate_still_misleads':poisoned,
              'final_view_has_no_pending_history':no_history}
    report=dict(baseline_passed=old['passed'],baseline_total=old['total'],fixtures=tests,
                controls=controls,scope='Final current state only. No transport, terminal, agent, or real failure frequency.')
    print(json.dumps(report,indent=2))
    if not all(controls.values()) or old['passed']!=old['total'] or any(
        t['stats']['ordered_wrong'] or t['stats']['snapshot_wrong'] or t['stats']['snapshot_bad_prefix'] for t in tests):
        raise SystemExit(1)
if __name__=='__main__': main()
