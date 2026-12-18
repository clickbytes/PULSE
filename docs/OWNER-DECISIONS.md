# Decisions that wait for the owner

Written in iteration 3 (2026-12-15) so that every open topic that code cannot close has one place, a recommendation and the smallest answer that closes it. Nothing here is decided until the owner says so. The register of everything else is [OPEN-ITEMS.md](OPEN-ITEMS.md).

| # | Question | Why it waits | Recommendation | Smallest answer that closes it |
|---|---|---|---|---|
| O1 | Merge the stacked pull requests #1 to #6 of clickbytes/PULSE? | Agents do not merge. All six are mergeable. Each is based on the previous one (#1 on `main`, #6 on #5's branch `iter/it2-m2-ui`); #5 and #6 are drafts. CI is green on #2 to #6; #6 is the work of iteration 3. | Merge in order #1 → #6, or squash the chain into `main` in one merge of #6's branch after review. | "merge the chain" or "merge up to #N". |
| O2 | Walk the window by keyboard once (exit criterion X6). | Only a person can say whether the window is usable; tests drive every key, a person has not. | 15 minutes with `docs/UI-WALKTHROUGH.md` on half-life-3; note each step that feels wrong. | A list of steps that felt wrong, or "fine". |
| O3 | File the egui_dock accessibility fix upstream (D36)? | Filing is a public post in another project. | Yes: one issue with the proposed one-line fix; PULSE keeps its own check on meanwhile. | "file it" or "no". |
| O4 | Checkout identity: should two clones of one history share a reading cursor (D25, REVIEW-IT2 N4)? | It changes what "seen up to here" means. | Keep sharing (today's behaviour) until a second machine or clone is in real use. | "keep" or "per checkout". |
| O5 | Name, license and release (D09). | Legal and product choice. | Keep "PULSE" as a working name; choose a license before any binary leaves the lab. | A license name, or "not yet". |
| O6 | Data interchange, clock, backups, size limits (D11). | Needs the owner's target datasets. | State the largest repository PULSE must open (today's measure: 9 900 records, first queue under 1 s). | A size, such as "50 000 records". |
| O7 | Provider and agent rules: versions, consent, budget, retries (D12). | No executor adapter exists yet; nothing runs agents. | Decide when the first adapter is planned, not before. | "later" closes it for now. |
| O8 | Next concurrent research project (D10). | Intentionally unassigned. | No action until wanted. | None needed. |
| O9 | Rename the edit class `post-release` (D27)? | It is a format change for every reader of the output. | Defer to the next format version. | "defer" or a new name. |
| O10 | A native folder picker in the start dialog? | It needs a new dependency (the `rfd` crate) and a system dialog the tests cannot drive. | Yes once the dialog is used daily; a typed path meanwhile. | "add the picker" or "typed path is fine". |
| O11 | Should a projects folder also list repositories one level deeper (for example `D:\Git\physics\*` under `D:\Git`)? | Deeper scans find more but also list repositories nested inside projects. | Depth 1 only; add `D:\Git\physics` as its own projects folder. | "depth 1" or "depth 2". |
| O12 | Icons for the window: the prototype's own 27 SVG icons, or the Phosphor set (egui-phosphor 0.15, about 1500 icons)? | The prototype's icons match it exactly but are few; Phosphor has breadth but a different look. See docs/THEME.md. | The prototype's own. | "prototype" or "phosphor". |
| O13 | UI font: Inter bundled (OFL, the same on every platform and in CI), or the system Segoe UI (the prototype's exactly, on Windows only)? | Segoe UI cannot be bundled; elsewhere it falls back to another font. | Inter. | "inter" or "system". |
| O14 | Plan a light theme now, or dark only? | Tokens by role make a light theme a data change later. | Dark only, tokens ready. | "dark" or "both". |
