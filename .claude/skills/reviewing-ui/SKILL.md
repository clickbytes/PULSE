---
name: reviewing-ui
description: Judges pictures of the PULSE mockup or window and writes remarks in one fixed form. Use when asked to review, critique or compare a screen, or after a change of layout, spacing, type, colour or wording on screen. Not for work without a visible result, and not for inventing a new look.
---

# Reviewing the interface

The job is to say where a reader is held up or misled, from pictures, with evidence. The pictures come
from made-up data: they show a layout, never a result.

## Sources of truth, in this order

A later source never overrides an earlier one. Read them; do not copy their values into remarks from memory.

1. `AGENTS.md`: the working agreement, including the rule about windows.
2. `docs/THEME-READABLE-PL.md`: the rules and measures of the theme.
3. `design/mockup/workbench/theme/tokens.json`: the values in force. A written value that has a token is
   wrong; a value that has no token is a finding, not a reason to invent one.
4. `docs/DECISIONS.md`: what is settled and what is only a candidate. Do not reopen a settled decision.

`docs/UX-RESEARCH-PL.md` explains why and holds proposals. A proposal there is not a rule yet: say so when a
remark rests on it.

## Never show a window

Never put a PULSE window or a visible browser on the owner's desktop, and never take their focus or keys.
Do not use `cargo run -p pulse-ui`, and do not use a tool that needs a visible window to take a picture.

## Pictures

Run from the root of the checkout. Choose an output folder outside the checkout, where the machine's
instructions put build output; `<out>` stands for it below.

Mockup (headless browser):

    python tools/mockup.py shots --model design/mockup/workbench --out <out>
    python tools/mockup.py shots compare records --model design/mockup/workbench --size 1920x1080 --out <out>

The names of the states, and what each one opens, are under `shots` in
`design/mockup/workbench/mockup.json`. `--errors` lists the error boxes of the viewer without pictures.
The mockup should draw with the fonts in `ui/assets/fonts`. Unless `tools/mockup*.py` embeds them
(`rg "@font-face" tools -g "mockup*"`), the browser uses the fonts of the machine: then mark a cut or a wrap that depends
on a few pixels as `inferred`, and compare widths only between pictures of one machine.

Window (in memory, no window):

    cargo test -p pulse-ui --features snapshots

The pictures are in `ui/tests/snapshots`. Put the cargo target folder on the build drive. A difference
writes a `.new.png` next to the accepted picture: look at it. Never set `UPDATE_SNAPSHOTS` to make a run
pass. If a real window is needed at all, only `tools/windows_window.ps1` (off screen by default) or, on
Linux, `tools/linux_window.sh`.

## Order of work

1. Say in one sentence who reads this screen and what they want to know. A page answers about its record;
   a panel or a tree helps to find or to act. Judge each for its own job. A state may be named for a panel
   (`records`), with another page behind it: its `do` list says what it is about. Judge that part first,
   then whether the rest of the window fits with it. Given several pictures, report what they share once.
2. Look at every picture, at 1440 wide and, when you can, one narrower and one wider. Write all remarks now.
   When you were handed finished pictures, judge those and say which widths are missing.
3. Only then run the automatic checks, and add what they find that you did not:

       python tools/mockup.py check --model design/mockup/workbench
       python tools/test_mockup_readable.py --report
       python -m unittest tools/test_mockup_readable.py

   The report exits with 1 when it lists violations. A skipped test or a "not measured" line means
   unchecked, not passed. A clean check does not show
   that the screen is good.
4. Order the remarks by their effect on the reader and keep the few that matter.
5. If you were also asked to fix: change, take the same pictures again, compare. At most two rounds; what
   is left after the second goes into the report.

## Questions the check cannot answer

1. Does the first view, without scrolling, answer the reader's question? Would a glance of 15 seconds tell
   what it is about and what state it is in?
2. Is each fact there once? Look across the page, the side panels, the bottom panel, the tree, the tab and
   the status line, and name what repeats.
3. Is the space inside a group clearly smaller than the space between groups, and is it plain which heading,
   explanation or note belongs to what?
4. Does what stands under one another share one left edge? Name each extra edge.
5. What is cut off, wraps badly, overlaps or is pushed out: names, numbers, buttons, the end of a sentence?
6. Would the state still be clear with no colour: is there a word or a sign? Do two things that look alike
   behave alike, and can a link, a button and a label be told apart?
7. Does the screen claim more certainty than the records hold? Watch for a missing value shown as zero or
   not at all, a described run that reads as a performed one, and a conclusion that no record states.
8. Does one word name one thing, here and on the other screens? Would a newcomer understand it?
9. Are numbers readable against each other: units, precision, alignment, and the limit next to the value?
10. What would a long name, one item, no item or an error do here? A still picture may not show it: ask.

## What is not a fault

- Density in lists, trees, tables and tool panels. This is a tool for experts: many rows are the purpose.
  Report a list only when rows cannot be told apart, scanned or read in full.
- Short text in the 13 px of lists and panels. Reading pages are judged by the reading rules.
- Taste. No remarks on style, fashion or what you would have chosen. A remark needs an effect on a reader;
  without one, leave it out.
- The banner and the labels that mark made-up or unverified data. They are meant to be seen; report only
  their number or place when they bury the content.

## The form of a remark

    N. Screen: <state and width>
       Place: <panel, section, element>
       Seen: <what the picture shows, quoting the words on it>
       Measure: <count or size; "approx." when read from the picture>
       Effect: <what the reader cannot do, or gets wrong>
       Proposal: <one concrete change, with the token or rule when there is one>
       Certainty: observed | inferred | guess

`observed` is visible in the picture. `inferred` follows from the picture and a source you name. `guess`
is about what a still picture cannot show: behaviour, keyboard, focus, scrolling, how long a reader takes.

End with what you did not look at: states, widths, the window, behaviour. Your remarks are unconfirmed until
the owner or a measurement confirms them.
