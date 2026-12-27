# Documents of PULSE

Built by `python tools/docs.py index` from the documents themselves; do not edit it by hand.

- **current**: true today, checked against the code.
- **plan**: intended; its first line says how much is done. Open work is in the [issues](https://github.com/clickbytes/PULSE/issues).
- **record**: a review, a measurement or a log of its day; not updated.

## Start here

- [Architecture, as built and as intended](ARCHITECTURE.md)
- [Rozwiązania badawcze w PULSE](RESEARCH-SOLUTION-PL.md)
- [Keyboard walkthrough on half-life-3 (exit criteria X1 to X7)](UI-WALKTHROUGH.md)
- [`pulse` command line](CLI.md)
- [Local CI](LOCAL-CI.md)

## The window

- [Workspace and interaction specification](UX.md)
- [Szkielet okna: konteksty, miejsca, panele i połączenia](UI-FRAMEWORK-PL.md)
- [Interfejs ludzkim językiem](PLAIN-LANGUAGE-PL.md)
- [THEME: the look of the window](THEME.md)
- [Control channel (C3): threat model and test list](CONTROL-CHANNEL.md)

## Studies, experiments and claims

- [Structured solution authoring](SOLUTION-AUTHORING.md)
- [Inventory-only solution comparison](SOLUTION-INVENTORY.md)
- [Solution snapshot recovery](SOLUTION-RECOVERY.md)
- [Read-only rule bundles](EXPERIMENTS.md)
- [Structured experiment authoring](EXPERIMENT-AUTHORING.md)
- [Local experiment checks](EXPERIMENT-CHECKS.md)
- [Local experiment handoffs](EXPERIMENT-HANDOFF.md)
- [Opt-in SEED experiment history](EXPERIMENT-HISTORY.md)
- [Read-only experiment lineage](EXPERIMENT-LINEAGE.md)
- [Reopen a selected experiment sample](EXPERIMENT-REPLAY.md)
- [Claim drafts](CLAIM-DRAFTS.md)
- [Claim wording from a selected retained receipt](CLAIM-COMPARISON.md)
- [Draft origins](DRAFT-ORIGINS.md)
- [Saved research pins](SAVED-PINS.md)
- [Find a path through solution relationships](RELATIONSHIP-PATHS.md)
- [Compare the same document across solution snapshots](DOCUMENT-COMPARISON.md)
- [Portable dashboard layout](DASHBOARD-AUTHORING.md)
- [Wizard visual QA](WIZARD-VISUAL.md)

## Checks, judgements and the inbox

- [From a selected measurement to a local decision](LOCAL-VERIFICATION.md)
- [Record an editorial decision about a verified sample](EDITORIAL-CLI.md)
- [Exact editorial links from a research selection](EDITORIAL-CONTEXT.md)
- [Compare local challenge recordings](CHALLENGE-CLI.md)
- [Recorded dependents of a challenged claim](CHALLENGE-CONTEXT.md)
- [Research inbox](RESEARCH-INBOX.md)
- [Read the research inbox from the CLI](INBOX-CLI.md)
- [Reconstruct an archived observation behind a finding](RETAINED-EVIDENCE.md)
- [Startup review across local solutions](STARTUP-REVIEW.md)
- [Review time and circular evidence](REVIEW-TIME.md)
- [Offline window acceptance](OFFLINE-WINDOW.md)

## Decisions and rules

- [Decision register](DECISIONS.md)
- [Decisions that wait for the owner](OWNER-DECISIONS.md)
- [Open items register](OPEN-ITEMS.md)

## Plans and proposals

- [Acceptance matrix](ACCEPTANCE.md): done: A01 to A05 with tests, A06 to A14 in part as local slices; left: what needs a person, physical display scaling, a Linux desktop or a live provider (A12, A13 with everything disabled, A15, A16)
- [Badanie samo opisuje swoje dane](DATA-TYPES-PL.md): zrobione: odczyt `.data.json` i CSV (Folder, Git), tabela, kształt i niezgodności, opis poziomej osi wykresu; zostało: wykresy tworzone z deklaracji, plik pomocniczy w `research-kit`, podgląd bez opisu, inne formaty
- [Identity, provenance and time](DOMAIN.md): done: scoped keys, pinned revisions and samples, time cuts, challenged claims and local checks; left: HQ records, probe and delivery records, `pulse://` links
- [Editorial links from accepted findings](EDITORIAL-DESIGN.md): done: editorial events in the local store, the CLI and the window desk; left: findings in the evidence graph, and export or merge of the editorial history
- [Drzewo labu, panel Details i strony zamiast okienek](EXPLORER-PL.md): zrobione: część pierwsza w makiecie v2, a w oknie labu drzewo „By topic” i „Files”, panel Details dla zaznaczonej rzeczy, strony labu i projektu, krótkie nazwy i streszczenia; zostało: wiersze Details i Files jak w makiecie (#59) oraz to, co z §11 nie weszło.
- [Integrations and authority](INTEGRATIONS.md): done: local sample checks, local handoffs between studies and the [control channel](CONTROL-CHANNEL.md); left: a real agent CLI, LINKZ delivery, extensions, MCP and LAMB
- [Układ okna PULSE a dobre praktyki](LAYOUT-ANALYSIS-PL.md): zrobione: poprawki 1–9 w makiecie (§6), narzędzia układu i strona tezy w oknie (§7); zostało: pozostałe strony (#75).
- [One window for a repository of records and for a lab: size of the work](ONE-WINDOW-SIZING.md): done: #46 to #56, the repository drawn in the frame of the lab window behind `PULSE_NEW_FRAME=1` (`ui/src/solution/repo/`); left: #57, the new frame as the only one.
- [Skąd okno weźmie zdania stron „teza” i „pytanie”](PAGE-SENTENCES-PL.md): zrobione: strona tezy w oknie (`ui/src/solution/board/claim_page.rs` i `claim_page/`); zostało: strona pytania i pozostałe strony (#74, #75).
- [Iteration 2 plan: the first read-only window (M2 vertical slice)](PLAN-IT2.md): done: the tasks and the first window ([iteration log](ITERATIONS.md)); left: a person has not walked the window by keyboard (X6), no issue
- [Układ okna a makieta v2: analiza i plan](PLAN-LAYOUT-WORKBENCH-PL.md): zrobione: etapy 0–2, część etapów 3 i 4, a z etapu 5 repozytorium w nowej ramce za przełącznikiem `PULSE_NEW_FRAME=1`; zostało: jedno okno (#33, #57) i zgodność z makietą (#67).
- [Plan · PULSE on real research repositories](PLAN-REAL-REPOS.md): done: WP0 to WP6; left: nothing
- [PULSE i research-boilerplate — projekt środowiska badawczego](PLAN-RESEARCH-SOLUTION-PL.md): zrobione: plik rozwiązania i `pulse solution check`, odczyt z Git i katalogów, zapis i ponowne otwarcie, wiele źródeł, widoki badawcze i kreator; zostało: odbiór ręczny na drugim stanowisku i decyzje z końca dokumentu
- [Workbench v2 · iteracja 9–15](PLAN-WORKBENCH-TREE-PL.md): zrobione: w oknie labu drzewo labu z widokami „By topic” i „Files”, panel Details i akcje na zaznaczonej rzeczy; zostało: wiersze Details i Files jak w makiecie (#59).
- [Product charter](PRODUCT.md): done: a local window and command line over research files; left: agent requests to outside tools, sharing between projects and the rest in the [issues](https://github.com/clickbytes/PULSE/issues)
- [Explain a recorded challenge](RESEARCH-CHALLENGES.md): done: the review point, the challenge comparison in window and CLI, claim wording and direct citations; left: a recorded link between claim revisions, and a journal endpoint for experiment claims
- [Odbiór przepływu badania z dwiema publikacjami](RESEARCH-FIELD-PL.md): zrobione: scenariusz i skrypt przygotowujący kopie; zostało: sesja z badaczem
- [Badanie z pierwszych zasad i stół roboczy w stylu IDE](RESEARCH-MODEL-PL.md): zrobione: okno badań ze stołem roboczym (drzewo, karty, panele problemów, sprawdzeń i decyzji, paleta, szczegóły); zostało: zgodność z makietą (#67) i zwykłe repozytoria w nowym oknie (#33)
- [Jedna struktura badania](RESEARCH-STRUCTURE-PL.md): zrobione: opis danych `.data.json` ([DATA-TYPES-PL.md](DATA-TYPES-PL.md)); zostało: układ plików z §5 i jedno okno dla Records i Research (#33, #57)
- [The main window: start dialog and docked shell](SHELL.md): done: S1, S1b, S2, S3; left: S4 and S6 done in part, S5 not done; this window is to be replaced by the one-window work ([#33](https://github.com/clickbytes/PULSE/issues/33)).
- [Motyw „Czytelny”: zasady i wartości](THEME-READABLE-PL.md): zrobione: makieta (§5), a w oknie kroki 1, 2 i 4 z §6; zostało: kroki 3, 5, 6 i 7 (#74, #75).
- [Stół roboczy oczami naukowca: szczegółowy projekt](WORKBENCH-LAB-PL.md): zrobione: część w makiecie v2 i w oknie labu (między innymi „Can I rely on this?”, „Needs attention”, „To review”, „What changed”); zostało: reszta, śledzona w #67.

## Records

- [Combined snapshot publication and backup recovery](COMBINED-RECOVERY.md)
- [Cost of comparing one retained document](COMPARE-COST.md)
- [Independent claim draft review](DRAFT-REVIEW.md)
- [Editorial process termination](EDITORIAL-RECOVERY.md)
- [Editorial implementation review](EDITORIAL-REVIEW.md)
- [Combined graph, table, and inspector scale test](GRAPH-WINDOW-SCALE.md)
- [Solution input impact at scale](IMPACT-SCALE.md)
- [Implementation report · M0–M1 on real repositories](IMPLEMENTATION-REPORT.md)
- [Pakiet wdrożeniowy Workbench 9–15](IMPLEMENTATION-WORKBENCH-TREE-PL.md)
- [Local inbox and editorial ledger scale](INBOX-SCALE.md)
- [Iteration log](ITERATIONS.md)
- [Navigation on a 50,000-row experiment](NAVIGATION-SCALE.md)
- [Offline research acceptance](OFFLINE-RESEARCH.md)
- [Saved pin review](PIN-REVIEW.md)
- [PULSE · widok badań według makiety SEED](PLAN-SEED-UI-PL.md)
- [PULSE · plan prac UX/UI](PLAN-UXUI-PL.md)
- [Research workflow gaps](RESEARCH-GAPS.md)
- [Research debugger delivery log](RESEARCH-ITERATION.md)
- [Next research workflow slices](RESEARCH-NEXT.md)
- [Git-free solution scale](RESEARCH-SCALE.md)
- [Research Workspace review](RESEARCH-WORKSPACE-REVIEW.md)
- [Review CLOSE1: iteration 3 code changes](REVIEW-CLOSE1.md)
- [Fact check of today's documents (REVIEW-CLOSE2)](REVIEW-CLOSE2.md)
- [REVIEW-CLOSE3: independent correctness review](REVIEW-CLOSE3.md)
- [Review of debt batch wave 1, worker B's part (commit d49519a)](REVIEW-DEBT1.md)
- [Code review IT1: the Rust package (src/, tests/)](REVIEW-IT1.md)
- [Code review IT2: the fixes of IT1 and the code they added](REVIEW-IT2.md)
- [Code review IT3: shared reader, inbox, retrospective answer, workspace diverged rows](REVIEW-IT3.md)
- [Code review IT4: fixes for the IT3 findings, and the new code](REVIEW-IT4.md)
- [Code review IT5: records read by object id, and the dependant index](REVIEW-IT5.md)
- [Review of look round 3 (commits 1823e69, 09e22a5, a010261)](REVIEW-LOOK3.md)
- [Review of the panel abstraction (commit 04c1456)](REVIEW-PANELS.md)
- [Review of 4f60a6e: start dialog over the project list (SH1)](REVIEW-SHELL1.md)
- [Review of SHELL S2 and S3 (SH2)](REVIEW-SHELL2.md)
- [Review of commit 16a6e98 (SH3)](REVIEW-SHELL3.md)
- [Code review UI1: the view layer and the commands (src/view.rs, src/command.rs)](REVIEW-UI1.md)
- [Code review UI2: the window (ui/src, ui/tests), committed version](REVIEW-UI2.md)
- [Security review UI3: the control channel (ui/src/control.rs, flags in ui/src/main.rs)](REVIEW-UI3.md)
- [Independent startup check review](STARTUP-CHECKS.md)
- [THEME-COMPARE: the prototype against the window, region by region](THEME-COMPARE.md)
- [Research debugger acceptance traceability](TRACEABILITY.md)
- [Wygląd okna: czego uczy PhotoCraft i jak do tego podejść](UI-PHOTOCRAFT-PL.md)
- [Czytelność okna PULSE: co poprawić i w jakiej kolejności](UX-RESEARCH-PL.md)
- [Local verification recovery](VERIFICATION-RECOVERY.md)
- [Mixed research window workload](WINDOW-WORKLOAD.md)
- [Braki Rust wobec makiety Workbench v2](WORKBENCH-MOCKUP-GAPS-PL.md)
- [Iteracja Workbench 9–15](WORKBENCH-TREE-ITERATION-PL.md)
- [Workspace oracle: `pulse workspace` against independent git reads](WORKSPACE-ORACLE.md)
