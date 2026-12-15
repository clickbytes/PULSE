"""Synthetic contract examples for review 02. No agent, authority or external actions.
Run with Python >= 3.10. Prints JSON and returns 1 for any failed expectation.
One Model represents one live session and a single scoped verification.
"""
from dataclasses import dataclass, field
import json

@dataclass
class Model:
    live: bool = True
    connected: bool = True
    turn: str = "running"
    background: str = "unknown"
    pending: set = field(default_factory=set)
    closed: set = field(default_factory=set)
    alerts: int = 0
    advice: bool = False
    check: str = "not_run"
    run: str = ""
    digest: str = "A"
    start_digest: str = ""
    dirty: bool = False
    # In production the adapter must check session, epoch, stream and turn IDs.
    # This fixture uses normalized test input scoped to S1, E1, T1.

    def apply(self, event):
        scope, sep, body = event.partition("|")
        if sep and scope != "S1/E1/T1":
            return
        op,*a=(body if sep else event).split()
        if op == "change":
            if self.digest != a[0]:
                if self.check in ("pass","fail"): self.check="stale"
                self.dirty=True
                self.digest=a[0]
        elif op == "start":
            self.run,self.start_digest,self.dirty,self.check=a[0],self.digest,False,"running"
        elif op == "finish" and self.check=="running" and a[0]==self.run:
            if self.dirty or self.digest != self.start_digest:
                self.check="stale"
            elif self.start_digest=="?" or a[1] not in ("pass","fail"):
                self.check="unknown"
            else: self.check=a[1]
        elif op=="finish" and a[0]==self.run and self.check in ("pass","fail") and a[1]!=self.check:
            self.check="unknown"
        elif op in ("gap","exit"):
            self.connected=False
            if op=="exit": self.live=False
            self.turn="unknown"
            self.pending.clear()
            self.advice=False
        elif op=="resync" and self.live:
            # Synthetic authoritative snapshot with no pending requests.
            self.connected=True
            self.turn=a[0]
            self.pending.clear()
            self.advice=False
            self.background="unknown"
        elif op in ("screen","silence","view"):
            # Filtered by the hypothetical adapter, or not authoritative.
            return
        elif not self.connected:
            return
        elif op=="open" and self.turn=="running":
            if a[0] not in self.pending | self.closed:
                self.pending.add(a[0])
                self.alerts+=1
        elif op=="resolve":
            self.pending.discard(a[0])
            self.closed.add(a[0])
        elif op=="hook_hint" and self.turn=="running":
            self.advice=True
        elif op=="end" and self.turn=="running":
            self.turn=a[0] if a[0] in ("completed","interrupted","failed") else "unknown"
            self.closed.update(self.pending)
            self.pending.clear()
            self.advice=False
        elif op=="stop" and self.turn=="running":
            self.background=a[0]
            self.turn="response_seen"
            self.advice=False
            self.pending.clear()
        elif op=="continue" and self.turn=="response_seen":
            self.turn="running"
        elif op not in ("open","hook_hint","end","stop","continue","finish"):
            raise ValueError(event)

    def state(self):
        return dict(turn=self.turn,check=self.check,pending=sorted(self.pending),
                    alerts=self.alerts,live=self.live,connected=self.connected,
                    background=self.background,advice=self.advice)

cases=[]
def case(label, steps, **want):
    cases.append((label,steps.split(";"),want))

case("Codex completed without test","end completed",turn="completed",check="not_run")
case("Codex cancellation","end interrupted",turn="interrupted",check="not_run")
case("Codex API error","end failed",turn="failed",check="not_run")
case("Non-terminal enum on terminal event","end inProgress",turn="unknown")
case("Unknown enum","end new_status",turn="unknown")
case("Claude background","start b;stop active",turn="response_seen",background="active",check="running")
case("Claude absent list","stop unknown",turn="response_seen",background="unknown",check="not_run")
case("Continuation after stop","stop empty;continue",turn="running",check="not_run")
case("Hook without confirmed request","hook_hint",pending=[],advice=True,alerts=0)
case("Confirmed request","S1/E1/T1|open r",pending=["r"],alerts=1)
case("Duplicate across views","open r;view GUI;open r;view TUI",pending=["r"],alerts=1)
case("Clear on interrupt","open r;end interrupted;resolve r;open r",pending=[],alerts=1,turn="interrupted")
case("Resolve before old replay","resolve r;open r",pending=[],alerts=0)
case("Parallel requests","open r;open s;resolve r",pending=["s"],alerts=2)
case("Gap freezes pending","open r;gap;open s",pending=[],connected=False,turn="unknown")
case("Resync no alerts","open r;gap;resync running",pending=[],alerts=1,connected=True,turn="running")
case("Foreign event filtered","S2/E1/T1|end completed;S1/E1/T0|open r;S1/E0/T1|finish b pass",pending=[],turn="running",check="not_run")
case("Shell return","open r;exit;open s;resync running",live=False,connected=False,pending=[])
case("Bogus success text","screen SUCCESS;silence",turn="running",check="not_run")
case("Test outlives turn","start b;end completed",turn="completed",check="running")
case("Test failed after reply","start b;end completed;finish b fail",check="fail",turn="completed")
case("Matching evidence","start b;finish b pass",check="pass",turn="running")
case("Stale after success","start b;finish b pass;change B",check="stale")
case("Input changed then restored","start b;change B;change A;finish b pass",check="stale")
case("Different run","start b;start c;finish b pass",check="running")
case("No input digest","change ?;start b;finish b pass",check="unknown")
case("Orphan test result","finish b pass",check="not_run")
case("Conflicting results","start b;finish b fail;finish b pass",check="unknown")
case("Same result twice","start b;finish b pass;finish b pass",check="pass")
case("Another session resolves current question","open r;S2/E1/T1|resolve r",pending=["r"],alerts=1)
case("Passed test independent of agent failure","start b;finish b pass;end failed",turn="failed",check="pass")
case("Rerun after edit","start b;finish b pass;change B;start c;finish c pass",check="pass")

def run():
    results=[]
    for label,steps,want in cases:
        model=Model()
        for step in steps: model.apply(step)
        got=model.state()
        ok=all(got[k]==v for k,v in want.items())
        results.append(dict(label=label,events=steps,expected_subset=want,actual=got,ok=ok))
    return dict(passed=sum(row["ok"] for row in results),total=len(results),cases=results)
if __name__=="__main__":
    report=run()
    print(json.dumps(report,indent=2))
    raise SystemExit(report["passed"]!=report["total"])
