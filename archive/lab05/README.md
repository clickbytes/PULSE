# PULSE LAB 05

Reproducible experiments, not production components. Tested with Python 3.12.16 and SQLite 3.55.0 on Linux. Only standard library modules are used. From the extracted directory run each command separately. Use py -3 instead of python3 on Windows if installed. Windows has not been tested.

    python3 -B check.py
    python3 -B stress.py
    python3 -B edges.py
    python3 -B balance.py

Temporary databases are created and removed in the system temp directory. The two subprocesses in check.py intentionally exit with codes 31 and 32. The parent checks them. No network or provider calls. All CSV data is synthetic. The database, routes and IDs are simplified test inputs. See PULSE_REVIEW_05_PL.md.

- results.json and repeat.json contain two consecutive check.py runs before and after the numeric guard. The 22 checks matched. Metrics report [median, p95] in ms. Timings depend on the machine.
- stress.json is a high-degree query including JSON serialization.
- before.json and after.json record edges.py before and after numeric.patch. The original source is model_before.py. To reproduce the earlier behavior, copy that file as model.py in a separate test directory. Expected final nonfinite result is rejected.
- balance.json uses [challenges, supports, inconclusive]. The test preserves at least one row per present class under a total budget of 40. Display counts must not be interpreted as evidence weights.
