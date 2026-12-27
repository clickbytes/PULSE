# Keyboard walkthrough on half-life-3 (exit criteria X1 to X7)

**Status: current** · checked against the code 2026-12-27

The walkthrough of the repository window on a plain repository. The keys are in `pulse::command::CATALOG`. The tests in `ui/tests/walkthrough.rs` and `ui/tests/persist.rs` run the steps. The look of the lab window for a repository (`PULSE_NEW_FRAME=1`) is not covered here.

## Preconditions

- Repository: a clone of half-life-3 at `dfb5cec` (main). The same commit is in the bundle
  `fixtures/real/half-life-3.bundle`, which the tests clone.
- Start from a terminal in `<checkout>`, the folder of your PULSE clone. Only step 1 is typed in a terminal; every later step is a
  key press in the window.
- Expected numbers come from `fixtures/real/expected_view.json`: queue of 11, two need the author,
  all eleven are ready.

## Keys used

| Key | Action |
|---|---|
| J | next row in the Queue, or next row in the panel that has focus |
| K | previous row |
| Home, End | first row, last row of the focused panel |
| Enter | open the selected record in the Inspector |
| Tab, Shift+Tab | move focus to the next or previous panel |
| Ctrl+K | filter text box; typing an identifier and pressing Enter selects that record in the Inspector, also when it is not in the queue |
| A | toggle "needs author" |
| E | toggle "ready only" |
| Ctrl+R | open the revision picker; typing a revision and pressing Enter sets it |
| Esc | close the revision picker |
| Ctrl+Shift+0 | reset the layout |
| Ctrl+W | close the focused tab; refused for the Queue |
| Alt+F4 | close the window (operating system key, not a PULSE action) |

When a filter hides the selected row, J goes to the first visible row and K to the last one, not to the neighbour of the hidden row.

F5 reads HEAD again; when the window follows HEAD and HEAD has moved (checked by the worker when the window gains focus and every 10 seconds), the status bar says "HEAD moved to <short>; F5 reads it", and a view pinned to another revision shows no such note.

## Steps

Each step is "press X, expect Y". Y is one text that a kittest query must find on screen.

1. Run `cargo run -p pulse-ui --release -- <path to half-life-3>`. Expect "Queue". (X1: the tabs Queue, Inspector, Evidence and History are shown.)
2. Look at the Queue header. Expect "11 shown of 11". (X2)
3. Press J. Expect "Q-0001" in the first row, selected. (X2)
4. Press A. Expect "2 shown of 11". (X2: needs author, Q-0001 and T-0001)
5. Press A again. Expect "11 shown of 11". (X2)
6. Press E. Expect "Ready (on)" in the filter chips. The count stays "11 shown of 11", because all eleven records are ready on this repository. (X2, see Limits)
7. Press Ctrl+K, type "Q-0002", press Enter. Expect "1 shown of 11". (X2)
8. Press Ctrl+K, delete the text, press Enter. Expect "11 shown of 11". (X2)
9. Press Ctrl+K, type "C-0013", press Enter. Expect the Inspector title "S08 Lost City methane: its carbon is radiocarbon-dead". (X3; C-0013 is not in the queue)
10. Press Tab until the Evidence panel has focus. Expect "S-0007" among the support rows, with S-0001, S-0003 and S-0006 above it. (X3)
11. Press Home: the first card, S-0001, is highlighted. Expect "also supports: C-0006, C-0014, C-0016". J moves to S-0003 and K back to S-0001. (X3) Home and End work in the Queue and the Evidence panel only.
12. Press End. Expect "Cited in prose (not reliance)" as a heading, with I-0002 under it. (X3: prose citations are listed apart from reliance.)
13. Press Ctrl+R. Expect "HEAD" in the picker, with the tags listed after it. (X4) Press Esc; expect the picker closed (no "v0.7.0" visible). Press Ctrl+R again. (X6)
14. Type "9444f6d^" and press Enter. Expect "Viewing 9444f6d^; later corrections shown in amber" as the banner. (X4)
15. Press Ctrl+K, type "C-0012", press Enter. Expect "reported" in the Inspector status row. (X4: status at the parent of 9444f6d)
16. Look at the overlay under the status row. Expect "later correction: withdrawn". The overlay is a separate line; the status row still says "reported". (X4)
17. Press Ctrl+K, type "I-0002", press Enter. Expect "I-0002 is absent at 3c1912f" in the Inspector, and no status row and no title for I-0002 (the Queue may still show Q-0003, whose title is the same text). (X5: I-0002 is in main but not at 9444f6d^, which is 3c1912f)
18. Press Ctrl+Shift+0. Expect "layout reset" in the status bar. (X7)
19. Press Tab until the Queue tab has focus, then press Ctrl+W. Expect "Error: The Queue cannot be closed" in the status bar. (X7)
20. Press Alt+F4, then start the window with the command of step 1 again. Expect "Layout restored" in the status bar. (X7: the layout is read from the state file.)

## Exit criteria covered

| Criterion | Steps |
|---|---|
| X1 window and four tabs | 1 |
| X2 queue order, filters | 2 to 8 |
| X3 support and also-supports of C-0013 | 9 to 12 |
| X4 revision picker, correction overlay | 13 to 16 |
| X5 absent state names the revision | 17 |
| X6 every action by keyboard | all steps |
| X7 layout saved, reset, Queue not closable | 18 to 20 |

## Current record-document route

Start a fresh session on `main` for this additional check. The [Research Workspace review](RESEARCH-WORKSPACE-REVIEW.md) includes screenshots and test results.

1. Press J to select Q-0001. Press Ctrl+K, type `C-0013`, press ArrowDown, then Shift+Enter to open C-0013. The selection remains Q-0001.
2. Check that the C-0013 document opens beside Queue and the Inspector still previews Q-0001. **Open in tab** in the Inspector opens the record shown in that preview.
3. Press Enter while the loaded C-0013 document has focus. Check that the graph header names C-0013 and that the same ID appears beside **Back to document**.
4. Click S-0007 in the graph to inspect that source. Press Escape or activate **Back to document** to return to C-0013.

One click on a Queue or Explorer row shows the preview in the Inspector and opens no tab. A double click on the row, or **Open in tab** in the preview, opens the record's own tab. Enter in the Queue keeps the preview. The preview shows the whole title and statement; only list rows are shortened. Choosing a source (a supporting row in a document, in Evidence, or in Ctrl+K) never closes an open document. Zooming the Relations graph keeps the centre node where it was on the screen; a new depth or centre record puts the centre node in the middle of the canvas. An edge goes round the disc, id and title of every node that is not one of its ends: it bends at one corner of that node's rectangle or at two corners of one side, and a node it cannot pass is left alone while the others are still avoided. The field name of a link to the centre sits on a stretch of the edge that no node covers, and is left out when none is clear.

Ctrl+K filters the Queue as you type. Press Enter to select a highlighted suggestion, or Shift+Enter to open it in a tab. Escape, Shift+Enter on a suggestion and running a command restore the previous text filter. Clicking away keeps the typed filter.

Enter opens Relations only for a loaded, present document. Escape dismisses an active overlay or text field first. In a narrow window Ctrl+B toggles Explorer in the lower tab group.

Record tabs share the current revision. Older layouts retain their saved tab positions. Changing the project or revision, closing the originating tab or resetting the layout clears the graph's return destination.

## Limits

On half-life-3 every queue member is ready (no record has a blocked-by entry), so the ready filter does not change the list. Step 6 can only check the filter chip, not that rows disappear.
