"""Optional local schema probe. No model request and no project data."""
import json, tempfile, subprocess, pathlib

def run():
    with tempfile.TemporaryDirectory() as out:
        version = subprocess.check_output(["codex","--version"], text=True, timeout=15).strip()
        subprocess.run(["codex","app-server","generate-json-schema","--out",out],
                       check=True, stdout=subprocess.DEVNULL, timeout=40)
        def schema(name):
            return json.loads((pathlib.Path(out)/"v2"/(name+"Notification.json")).read_text('utf-8'))
        t = schema("TurnCompleted")
        r = schema("ServerRequestResolved")
        return {"version":version,"turn_envelope_required":t["required"],
            "turn_required":t["definitions"]["Turn"]["required"],
            "status_ref":t["definitions"]["Turn"]["properties"]["status"],
            "turn_enum":t["definitions"]["TurnStatus"]["enum"],
            "resolved_required":r["required"],"resolved_properties":sorted(r["properties"]),
            "scope":"Generated JSON schemas only. No live event was received."}

if __name__=="__main__":
    print(json.dumps(run(), indent=2))
