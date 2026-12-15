"""Run independent Linux PTY probes in batches. No claims on resource usage."""
import json,sys,subprocess
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

def probe(_):
    return json.loads(subprocess.check_output([sys.executable,str(Path(__file__).with_name('linux_pty_smoke.py'))], timeout=20))

if __name__=="__main__":
    batches=[]
    for size in (1,10,20):
        with ThreadPoolExecutor(max_workers=size) as pool:
            rows=list(pool.map(probe,range(size)))
        batches.append(dict(workers=size,results=rows))
    print(json.dumps(batches,indent=2))
