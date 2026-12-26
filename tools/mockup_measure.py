"""Measure the drawn mockup pages and list where the layout rules (D49) are broken.

    python tools/mockup_measure.py [--model design/mockup/workbench] [--browser PATH]
                                   [--json FILE] [--page NAME ...]

The page is built into a temporary folder, a script that reads positions and sizes is added to
that copy and its facts are read from --dump-dom; the rules are judged here. One headless browser
for each window size, so at most three at once; no window is shown. Heights, the target size and
the type sizes are read from theme/tokens.json of the model. Exit code 1 when a rule is broken,
2 when nothing could be measured. Standard library only.

A small point, node or link of a plot or graph is excused from the target size only where the script
made the same choice with an ordinary control of at least that size (WCAG 2.5.8, equivalent control):
it clicks the shape, then every such control, and compares what each left chosen. Excused shapes are
counted and the control is named. A document whose column is wider than page.reading, or that has a
second column beside it that is no aside, fills the width: it is not compared with other pages and its breadcrumb stands at the page margin.

Not measured: hover, focus and open boxes (only the pages as they open), text drawn on a canvas
or in a picture, and whether the text inside a part (not the part itself) keeps the left edge.
"""
import argparse
import html
import json
import re
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mockup  # noqa: E402
import prototype_shots  # noqa: E402

PAGES = ["start", "project", "lab", "claim", "question", "result", "compare", "history", "review", "problem", "graph", "help"]
WINDOWS = [(1440, 900), (1920, 1020), (1100, 800)]
PRIMARIES = 1  # filled main buttons in a page area
STATUS_ITEMS = 3
ROUNDING = 0.5  # px a box may be off a named size
EDGE = 1.0  # px two left edges may differ
TYPE_OFF = 0.1  # px a drawn type size may be off a named one

# the classes of the widgets that are one row of a list: only these may be 44 px high or more
LIST_ROWS = {"item", "row", "timeline-item", "tree-item", "result-row", "problem-row", "check-item", "trust-item", "provenance-step"}
ROW_ROLES = {"option", "treeitem", "listitem", "row"}

RULES = {
    "open": "the page opens without an error",
    "height": "1. heights of buttons and selects on the page",
    "target": "2. targets of at least {target} x {target} px",
    "edge": "3. one left edge of a document",
    "type": "4. the type sizes on screen",
    "primary": "5. one primary button on a page",
    "status": "6. at most three status items",
    "word": "7. no word broken over two lines",
    "sideways": "7. no sideways scrolling",
}

SCRIPT = r"""
addEventListener('load', async () => {
  const out = { pages: {}, inner: [innerWidth, innerHeight], fault: null };
  const done = () => {
    const pre = document.body.appendChild(document.createElement('pre'));
    pre.id = 'measure-result';
    pre.textContent = JSON.stringify(out);
  };
  try {
    const T = window.MOCKUP_TEST, job = @@JOB@@;
    const all = (s, r = document) => [...r.querySelectorAll(s)];
    let errors = [];
    addEventListener('error', (e) => errors.push(e.message));
    const logged = console.error;
    console.error = (...a) => { errors.push(a.join(' ')); logged(...a); };
    const css = (e, p) => getComputedStyle(e, p);
    const round = (v) => Math.round(v * 100) / 100;
    const shown = (e) => e.getClientRects().length > 0 && css(e).visibility !== 'hidden' && !e.closest('.sr-only');
    const STATE = new Set(['on', 'selected', 'active']);
    const classes = (e) => [...e.classList].filter((c) => !STATE.has(c));
    const own = (e) => e.tagName.toLowerCase() + classes(e).slice(0, 2).map((c) => '.' + c).join('');
    // an element without a class is told by the nearest one that has one
    const desc = (e) => {
      if (classes(e).length) return own(e);
      const up = e.parentElement && e.parentElement.closest('[class]');
      return (up && up !== document.body ? own(up) + ' ' : '') + e.tagName.toLowerCase();
    };
    const name = (e) => String(e.getAttribute('aria-label') || e.textContent || e.title || (e.labels && e.labels[0] && e.labels[0].textContent) || '').replace(/\s+/g, ' ').trim().slice(0, 40);

    // a link that stands in running text: it is drawn inline and there are words beside it
    const INTERACTIVE = 'a[href], button, input, select, textarea, summary, [tabindex]';
    const prose = (node, skip) => [...node.childNodes].some((n) => {
      if (n === skip) return false;
      if (n.nodeType === 3) return /\p{L}/u.test(n.data);
      return n.nodeType === 1 && css(n).display === 'inline' && !n.matches(INTERACTIVE) && prose(n, skip);
    });
    const inSentence = (e) => {
      if (e.ownerSVGElement || e.matches('.button, input, select, textarea') || !css(e).display.startsWith('inline')) return false;
      let inner = e, up = e.parentElement;
      while (up) {
        if (prose(up, inner)) return true;
        if (css(up).display !== 'inline') return false;
        inner = up;
        up = up.parentElement;
      }
      return false;
    };

    const targets = () => {
      const found = new Set(all('a[href], button, input, select, textarea, summary, [tabindex], [role=button], [role=tab], [role=treeitem], [role=option], [role=menuitem], [data-pt]'));
      // what only shows a pointer is clickable too: the outermost element that does
      all('body *').forEach((e) => {
        if (css(e).cursor === 'pointer' && css(e.parentElement).cursor !== 'pointer' && !e.closest('button, a[href], summary, label')) found.add(e);
      });
      return [...found].filter((e) => shown(e) && e.type !== 'hidden');
    };

    const words = (node, parent, broken) => {
      const range = document.createRange();
      // a line may break after a space, a hyphen, a dash or a slash, and nowhere else
      for (const m of node.data.matchAll(/[^\s\-\/\u2013\u2014\u200b]+/g)) {
        range.setStart(node, m.index);
        range.setEnd(node, m.index + m[0].length);
        const rects = [...range.getClientRects()].filter((r) => r.width > 0);
        if (rects.length > 1 && rects.some((r) => r.top - rects[0].top > rects[0].height / 2)) {
          const cut = [];
          let line = null;
          for (let i = 0; i < m[0].length; i++) {
            range.setStart(node, m.index + i);
            range.setEnd(node, m.index + i + 1);
            const r = range.getBoundingClientRect();
            if (line === null || r.top - line > r.height / 2) { cut.push(''); line = r.top; }
            cut[cut.length - 1] += m[0][i];
          }
          broken.push({ el: desc(parent), word: m[0].slice(0, 30), cut: cut.join('/').slice(0, 40) });
        }
      }
    };

    const texts = () => {
      const sizes = [], broken = [];
      const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      while (walk.nextNode()) {
        const node = walk.currentNode, e = node.parentElement;
        if (!node.data.trim() || e.closest('script, style, option, title, desc, .sr-only') || css(e).visibility === 'hidden') continue;
        const range = document.createRange();
        range.selectNodeContents(node);
        if (![...range.getClientRects()].some((r) => r.width > 0 && r.height > 0)) continue;
        let size = parseFloat(css(e).fontSize);
        const svg = !!e.ownerSVGElement;
        if (svg) {
          const m = e.getScreenCTM();
          size *= Math.hypot(m.c, m.d);
        }
        sizes.push({ el: svg ? desc(e.closest('svg')) + ' ' + e.tagName : desc(e), size: round(size), text: node.data.trim().slice(0, 30), svg });
        if (!svg) words(node, e, broken);
      }
      // text that the style sheet writes, and the text of fields
      for (const e of all('body *')) {
        if (!shown(e) || e.ownerSVGElement) continue;
        for (const p of ['::before', '::after']) {
          const s = css(e, p);
          if (/^".*[\p{L}\p{N}].*"$/u.test(s.content) && s.display !== 'none' && s.visibility !== 'hidden' && s.opacity !== '0')
            sizes.push({ el: desc(e) + p, size: round(parseFloat(s.fontSize)), text: s.content.slice(1, 31), svg: false });
        }
        if (e.matches('select, textarea, input:not([type=checkbox], [type=radio], [type=range])'))
          sizes.push({ el: desc(e), size: round(parseFloat(css(e).fontSize)), text: name(e), svg: false });
      }
      return { sizes, broken };
    };

    // the direct parts of the column; a wrapper that also holds the aside is looked into
    const parts = (node) => [...node.children].flatMap((e) => (e.matches('.aside') ? [] : e.querySelector('.aside') ? parts(e) : [e]));
    // where the first letter or sign of the path is drawn
    const ink = (root) => {
      const lefts = [];
      const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
      while (walk.nextNode()) {
        const n = walk.currentNode;
        if (!n.data.trim() || n.parentElement.closest('.sr-only, svg')) continue;
        const range = document.createRange();
        range.setStart(n, n.data.length - n.data.trimStart().length);
        range.setEnd(n, n.data.trimEnd().length);
        const r = range.getClientRects()[0];
        if (r && r.width) lefts.push(r.left);
      }
      all('svg', root).filter(shown).forEach((s) => lefts.push(s.getBoundingClientRect().left));
      return lefts.length ? round(Math.min(...lefts)) : null;
    };

    const area = (page) => {
      const box = page.getBoundingClientRect(), doc = page.querySelector('.document');
      const path = (page.closest('.editor-group') || document).querySelector('.breadcrumb');
      let column = [], beside = false, shared = false;
      if (doc) {
        column = parts(doc).filter(shown).map((e) => ({ el: desc(e), name: name(e), x: round(e.getBoundingClientRect().left), w: round(e.getBoundingClientRect().width), right: e.getBoundingClientRect().right }));
        const right = Math.max(...column.map((p) => p.right));
        beside = all('.aside', doc).filter(shown).some((a) => a.getBoundingClientRect().left >= right - 1);
        // something else of the page stands beside the column, so the page shares its width out
        const own = doc.getBoundingClientRect();
        shared = all('*', page).some((e) => {
          if (e.contains(doc) || doc.contains(e) || e.closest('.aside') || !shown(e)) return false;
          const r = e.getBoundingClientRect();
          return r.width > 0 && r.height > 0 && (r.left >= own.right - 1 || r.right <= own.left + 1) && r.top < own.bottom && r.bottom > own.top;
        });
      }
      return {
        left: round(box.left), width: round(box.width), scroll: [page.scrollWidth, page.clientWidth], document: !!doc, beside, shared,
        parts: column.map(({ right, ...p }) => p), crumb: path && shown(path) ? ink(path) : null,
        primaries: all('.button.primary', page).filter(shown).map(name),
      };
    };

    // A small shape of a plot or graph is excused when an ordinary control makes the same choice. That is
    // tried, not assumed: the shape is clicked, then each control, and what is left chosen is compared.
    const DRAWING = 'svg.plot, .graph-scroll svg';
    const isShape = (e) => !!e.ownerSVGElement && !!e.closest(DRAWING);
    const click = (e) => e.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
    const flat = (v, at, into) => {
      if (v && typeof v === 'object') Object.keys(v).forEach((k) => flat(v[k], at + '/' + k, into));
      else into[at] = v;
      return into;
    };
    // what is chosen and which tab is open; what a widget only remembers about itself is left out
    const chosen = () => {
      const { memory, ...state } = T.snapshot();
      const tab = document.querySelector('[role=tab][aria-selected=true]');
      return flat(state, '', { tab: tab ? tab.textContent : '' });
    };
    const said = (e) => {
      const row = e.closest('tr');
      if (row) return 'a row of ' + (row.closest('figure') ? desc(row.closest('figure')) : desc(row.closest('table')));
      return e.closest('li, [role=listitem], [role=treeitem]') ? 'a list entry (' + desc(e) + ')' : desc(e);
    };
    const equivalents = (page, small) => {
      const open = () => { document.activeElement && document.activeElement.blur(); T.start(['shot', page]); };
      const shapes = () => targets().filter(isShape);
      const controls = () => targets().filter((e) => {
        const r = e.getBoundingClientRect();
        return !e.ownerSVGElement && !e.disabled && r.width >= small - 0.5 && r.height >= small - 0.5;
      });
      // every choice an ordinary control offers: a click, or one entry of a select; rows and the page first
      open();
      const rank = (e) => (e.closest('tr') ? 0 : e.closest('.editor-group-page') ? 1 : 2);
      const moves = controls().flatMap((e, i) => (e.tagName === 'SELECT' ? [...e.options].map((o) => [i, o.value, rank(e)]) : [[i, null, rank(e)]]))
        .sort((p, q) => p[2] - q[2]);
      const make = ([i, value]) => {
        const e = controls()[i];
        if (!e) return null;
        const what = said(e);
        if (value === null) click(e);
        else { e.value = value; e.dispatchEvent(new Event('change', { bubbles: true })); }
        return what;
      };
      // A shape is clicked while another shape is chosen: then what it changes is its choice, and not
      // only what any first click does, such as opening a panel. Each control is tried once from there.
      const count = shapes().length, bases = new Map(), after = new Map();
      const start = (other) => { open(); if (other !== null) { const e = shapes()[other]; if (e) click(e); } };
      const base = (other) => { if (!bases.has(other)) { start(other); bases.set(other, chosen()); } return bases.get(other); };
      const search = (other, fits) => {
        if (!after.has(other)) after.set(other, { results: [], next: 0 });
        const seen = after.get(other);
        let hit = seen.results.find(fits);
        while (!hit && seen.next < moves.length) {
          start(other);
          const what = make(moves[seen.next++]);
          if (!what) continue;
          seen.results.push({ what, state: chosen() });
          if (fits(seen.results.at(-1))) hit = seen.results.at(-1);
        }
        return hit;
      };
      const found = [];
      for (let n = 0; n < count; n++) {
        let answer = null;
        for (const other of count > 1 ? [0, 1, 2].filter((k) => k !== n && k < count) : [null]) {
          const before = base(other);
          start(other);
          const shape = shapes()[n];
          if (!shape) break;
          click(shape);
          const now = chosen();
          const changed = Object.keys({ ...before, ...now }).filter((k) => before[k] !== now[k]);
          if (!changed.length) continue;
          const same = search(other, (t) => t.state.tab === now.tab && changed.every((k) => t.state[k] === now[k]));
          answer = same ? same.what : null;
          break;
        }
        found.push(answer);
      }
      return found;
    };

    for (const page of job.pages) {
      try {
        errors = [];
        all('[data-scroll]').forEach((e) => { e.scrollTop = 0; e.scrollLeft = 0; });
        document.activeElement && document.activeElement.blur();
        T.start(['shot', page]);
        document.body.offsetHeight;
        await document.fonts.ready;
        const areas = all('.editor-group-page').filter(shown);
        const controls = targets().map((e) => {
          const label = e.matches('input') && e.closest('label');
          const r = (label || e).getBoundingClientRect();
          return {
            el: desc(e), name: name(e), tag: e.tagName.toLowerCase(), classes: classes(e), role: e.getAttribute('role'),
            w: round(r.width), h: round(r.height), page: areas.some((a) => a.contains(e)),
            listed: !!e.closest('li, tr'), sentence: inSentence(e), shape: isShape(e), equivalent: null,
          };
        });
        const small = (c) => c.shape && (c.w < job.target - 0.5 || c.h < job.target - 0.5);
        const bar = document.querySelector('.status-bar');
        const inBar = (e) => e.getBoundingClientRect().top < bar.getBoundingClientRect().bottom - 1;
        const t = texts();
        out.pages[page] = {
          errors: errors.concat(all('[data-mockup-error]').map((e) => e.getAttribute('data-mockup-error')), document.title.startsWith('ERR') ? [document.title] : []),
          areas: areas.map(area), controls, sizes: t.sizes, broken: t.broken,
          status: bar && shown(bar) ? all('.status-item', bar).filter((e) => shown(e) && inBar(e)).map((e) => e.textContent.replace(/\s+/g, ' ').trim().slice(0, 24)) : null,
          sideways: [document.documentElement.scrollWidth, innerWidth], canvas: all('canvas').filter(shown).length,
        };
        // last, because it clicks: the controls above stand in the order of targets()
        if (controls.some(small)) {
          const answers = equivalents(page, job.target);
          controls.filter((c) => c.shape).forEach((c, n) => { c.equivalent = answers[n] || null; });
          errors.forEach((e) => out.pages[page].errors.push(e));
        }
      } catch (e) {
        out.pages[page] = { errors: [String(e.stack || e)], areas: [], controls: [], sizes: [], broken: [], status: null, sideways: [0, 0], canvas: 0, failed: true };
      }
    }
  } catch (e) {
    out.fault = String(e.stack || e);
  }
  done();
});
"""


# ---------------------------------------------------------------------------
# The rules: facts of the drawn pages in, violations out
# ---------------------------------------------------------------------------


def limits(tokens: dict) -> dict:
    """The numbers of the rules that theme/tokens.json names."""
    controls = tokens["controls"]
    sizes = sorted({role["size"] for role in tokens["type"].values() if isinstance(role, dict)})
    return {"compact": controls["compact"], "control": controls["control"], "item": controls["item"],
            "target": controls["target"], "sizes": sizes, "reading": tokens["page"]["reading"], "margin": tokens["page"]["margin"]}


def is_list_row(control: dict) -> bool:
    return bool(LIST_ROWS & set(control.get("classes") or [])) or control.get("role") in ROW_ROLES or bool(control.get("listed"))


def height_ok(control: dict, lim: dict) -> bool:
    h = control["h"]
    if any(abs(h - lim[k]) <= ROUNDING for k in ("compact", "control", "item")):
        return True
    return h > lim["item"] and is_list_row(control)


def too_small(control: dict, lim: dict) -> bool:
    return not control["sentence"] and (control["w"] < lim["target"] - ROUNDING or control["h"] < lim["target"] - ROUNDING)


def excused(facts: dict, lim: dict) -> list[dict]:
    """The small shapes of a drawing whose choice an ordinary control also makes."""
    return [c for c in facts.get("controls", []) if too_small(c, lim) and c.get("shape") and c.get("equivalent")]


def full_width(area: dict, lim: dict) -> bool:
    """The page fills the width: its column is wider than a column to read, or it has a second column that is no aside."""
    if not (area["document"] and area["parts"]):
        return False
    return bool(area.get("shared")) or Counter(p["w"] for p in area["parts"]).most_common(1)[0][0] > lim["reading"] + EDGE


def page_violations(facts: dict, lim: dict) -> tuple[list[dict], list[str]]:
    """What one page breaks in one window, and which rules could not be looked at there."""
    found, unchecked = [], []

    def add(rule, element, size, name=""):
        found.append({"rule": rule, "element": element, "size": size, "name": name})

    for error in facts.get("errors", []):
        add("open", "page", error.splitlines()[0][:100] if error else "error")
    if facts.get("failed"):
        return found, ["every layout rule (the page did not open)"]
    areas = facts.get("areas", [])
    if not areas:
        unchecked.append("heights, left edge, primary button and sideways scrolling of the page (no page area)")

    for c in facts.get("controls", []):
        if c["sentence"]:
            continue
        if c["page"] and c["tag"] in ("button", "select") and not height_ok(c, lim):
            add("height", c["el"], f"{c['h']:g} px high", c["name"])
        if too_small(c, lim) and not (c.get("shape") and c.get("equivalent")):
            add("target", c["el"], f"{c['w']:g}x{c['h']:g}", c["name"])

    for a in areas:
        if not a["document"] or not a["parts"]:
            unchecked.append("left edge and breadcrumb (no document on this page)")
        else:
            x = column_x(a)
            for p in a["parts"]:
                if abs(p["x"] - x) > EDGE:
                    add("edge", p["el"], f"{p['x'] - x:+.0f} px from the column", p["name"])
            if a["crumb"] is None:
                unchecked.append("breadcrumb (the page has none)")
            elif full_width(a, lim) and abs(a["crumb"] - a["left"] - lim["margin"]) > EDGE:
                add("edge", "div.breadcrumb", f"{a['crumb'] - a['left'] - lim['margin']:+.0f} px from the page margin")
            elif not full_width(a, lim) and abs(a["crumb"] - x) > EDGE:
                add("edge", "div.breadcrumb", f"{a['crumb'] - x:+.0f} px from the column")
        if len(a["primaries"]) > PRIMARIES:
            add("primary", ".button.primary", f"{len(a['primaries'])} on one page", ", ".join(a["primaries"]))
        if a["scroll"][0] > a["scroll"][1] + 1:
            add("sideways", "div.editor-group-page", f"{a['scroll'][0] - a['scroll'][1]} px too wide")
    if facts.get("sideways", [0, 0])[0] > facts.get("sideways", [0, 0])[1] + 1:
        add("sideways", "window", f"{facts['sideways'][0] - facts['sideways'][1]} px too wide")

    for t in facts.get("sizes", []):
        if not any(abs(t["size"] - s) <= TYPE_OFF for s in lim["sizes"]):
            add("type", t["el"], f"{t['size']:.1f} px", t["text"])

    status = facts.get("status")
    if status is None:
        unchecked.append("status items (no status bar)")
    elif len(status) > STATUS_ITEMS:
        add("status", "div.status-bar", f"{len(status)} items", ", ".join(status))

    for w in facts.get("broken", []):
        add("word", w["el"], f"\"{w['cut']}\"", w["word"])
    if facts.get("canvas"):
        unchecked.append("type and words drawn on a canvas")
    return found, unchecked


def column_x(area: dict) -> float:
    """The left edge most parts of the column share; of equally common ones the first."""
    return Counter(p["x"] for p in area["parts"]).most_common(1)[0][0]


def cross_page(measured: dict, lim: dict) -> tuple[list[tuple[str, str, dict]], list[str]]:
    """Pages with a column to read, drawn in the same room keep the same left edge.

    measured is {window: {page: facts}}. The room is the window with the place and width of the
    page area (which follow the side panels) and whether an aside stands beside the column."""
    groups: dict = {}
    for window, pages in measured.items():
        for page, facts in pages.items():
            for a in facts.get("areas", []):
                if a["document"] and a["parts"] and not full_width(a, lim):
                    groups.setdefault((window, a["left"], a["width"], a["beside"]), []).append((page, column_x(a)))
    found, notes = [], []
    for (window, _, width, beside), members in groups.items():
        if len(members) < 2:
            notes.append(f"{window}: left edge of {members[0][0]} not compared (no other document page "
                         f"{'with' if beside else 'without'} an aside at a page width of {width:g} px)")
            continue
        x = Counter(x for _, x in members).most_common(1)[0][0]
        for page, mine in members:
            if abs(mine - x) > EDGE:
                found.append((window, page, {"rule": "edge", "element": "article.document column",
                                             "size": f"{mine - x:+.0f} px from other pages", "name": f"x={mine:g}, others {x:g}"}))
    return found, notes


def full_width_pages(measured: dict, lim: dict) -> dict:
    """{page: windows} of the documents that fill the width."""
    at: dict = {}
    for window, pages in measured.items():
        for page, facts in pages.items():
            if any(full_width(a, lim) for a in facts.get("areas", [])):
                at.setdefault(page, []).append(window)
    return at


def judge(measured: dict, lim: dict) -> dict:
    """All violations, grouped, with a count for each page and window."""
    lines, raw, unchecked = [], [], []
    for window, pages in measured.items():
        for page, facts in pages.items():
            found, missing = page_violations(facts, lim)
            raw += [(window, page, v) for v in found]
            shapes = excused(facts, lim)
            lines.append({"window": window, "page": page, "unchecked": list(dict.fromkeys(missing)),
                          "excused": len(shapes), "equivalents": sorted({c["equivalent"] for c in shapes})})
    across, unchecked = cross_page(measured, lim)
    raw += across
    for line in lines:
        line["violations"] = sum(1 for w, p, _ in raw if (w, p) == (line["window"], line["page"]))
    groups: dict = {}
    for window, page, v in raw:
        g = groups.setdefault((v["rule"], v["element"], v["size"]), {"rule": v["rule"], "element": v["element"], "size": v["size"], "count": 0, "names": [], "at": {}})
        g["count"] += 1
        if v["name"] and v["name"] not in g["names"]:
            g["names"].append(v["name"])
        windows = g["at"].setdefault(page, [])
        if window not in windows:
            windows.append(window)
    order = list(RULES)
    return {"pages": lines, "violations": sorted(groups.values(), key=lambda g: (order.index(g["rule"]), g["element"], g["size"])),
            "unchecked": unchecked, "full_width": full_width_pages(measured, lim)}


def where(at: dict, windows: list[str]) -> str:
    """The pages of a violation, with the windows where not all of them."""
    return ", ".join(page + ("" if len(w) == len(windows) else " (" + ", ".join(x.split("x")[0] for x in w) + ")") for page, w in at.items())


def report(result: dict, lim: dict, windows: list[str]) -> str:
    out = []
    for line in result["pages"]:
        text = f"{line['page']} {line['window']}: {line['violations']} violation(s)"
        if line["excused"]:
            text += f"; excused: {line['excused']} shapes in a drawing, the same choice by {', '.join(line['equivalents'])}"
        if line["unchecked"]:
            text += "; not checked: " + "; ".join(line["unchecked"])
        out.append(text)
    out += result["unchecked"]
    if result["full_width"]:
        out.append("taken as full width (not compared with other pages, breadcrumb at the page margin): "
                   + where(result["full_width"], windows))
    for rule, title in RULES.items():
        groups = [g for g in result["violations"] if g["rule"] == rule]
        if not groups:
            continue
        out.append("")
        out.append(f"{title.format(**lim)}: {len(groups)} kind(s), {sum(g['count'] for g in groups)} case(s)")
        for g in groups:
            names = "; ".join(g["names"][:3]) + (f"; +{len(g['names']) - 3} more" if len(g["names"]) > 3 else "")
            out.append(f"  {g['element']}  {g['size']}" + (f"  \"{names}\"" if names else "") + f"  [{where(g['at'], windows)}]")
    total = sum(g["count"] for g in result["violations"])
    out.append("")
    out.append(f"total: {total} violation(s) in {len(result['violations'])} group(s), {len(result['pages'])} page views")
    return "\n".join(out)


# ---------------------------------------------------------------------------
# The browser
# ---------------------------------------------------------------------------


def dump(browser: str, work: Path, window: tuple[int, int], tag: str, source: str) -> dict:
    """Open one page headless and read what its script wrote into the element measure-result."""
    page = work / f"measure-{tag}.html"
    page.write_text(source, encoding="utf-8")
    argv = [browser, "--headless=new", "--disable-gpu", "--no-first-run", "--no-default-browser-check",
            f"--window-size={window[0]},{window[1]}", "--virtual-time-budget=10000",
            f"--user-data-dir={work / f'profile-{tag}'}", "--dump-dom", page.as_uri()]
    res = subprocess.run(argv, capture_output=True, timeout=90, check=False)
    found = re.findall(r'<pre id="measure-result">(.*?)</pre>', res.stdout.decode("utf-8", "replace"), re.S)
    if not found:
        raise RuntimeError(f"no result from the browser for {tag}")
    return json.loads(html.unescape(found[-1]))


# with --dump-dom the window size counts the edges of a window, so the page gets less than asked
PROBE = """<!doctype html><body><script>addEventListener('load', () => {
document.body.innerHTML = '<pre id="measure-result">[' + innerWidth + ',' + innerHeight + ']</pre>'; });</script>"""


def measure(browser: str, source: str, work: Path, size: tuple[int, int], pages: list[str], edges: tuple[int, int], target: int) -> dict:
    """One headless browser run over the pages in a window that draws a page of this size."""
    width, height = size
    tag = f"{width}x{height}"
    script = SCRIPT.replace("@@JOB@@", json.dumps({"pages": pages, "target": target}))
    out = dump(browser, work, (width + edges[0], height + edges[1]), tag, source + "<script>" + script + "</script>")
    if out["fault"]:
        raise RuntimeError(f"{tag}: {out['fault']}")
    if set(out["pages"]) != set(pages):
        raise RuntimeError(f"{tag}: not every page was measured")
    return out


def main(argv=None):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--model", default=str(Path(__file__).resolve().parent.parent / "design/mockup/workbench"))
    parser.add_argument("--browser")
    parser.add_argument("--json", help="write the violations and the measured facts to this file")
    parser.add_argument("--page", nargs="+", default=[], help="only these pages (names of shots); the default is " + " ".join(PAGES))
    args = parser.parse_args(argv)
    model = Path(args.model)
    lim = limits(json.loads((model / "theme/tokens.json").read_text(encoding="utf-8")))
    shots = mockup.manifest_of(model).get("shots") or {}
    pages = args.page or PAGES
    unknown = [p for p in pages if p not in shots]
    if unknown:
        print(f"unknown page {', '.join(unknown)}; choose from {', '.join(shots)}", file=sys.stderr)
        return 2
    browser = prototype_shots.find_browser(args.browser)
    source = mockup.render_html(model)
    work = Path(tempfile.mkdtemp(prefix="pulse-measure-"))
    try:
        inner = dump(browser, work, WINDOWS[0], "probe", PROBE)
        edges = (WINDOWS[0][0] - inner[0], WINDOWS[0][1] - inner[1])
        with ThreadPoolExecutor(max_workers=3) as pool:
            runs = list(pool.map(lambda s: measure(browser, source, work, s, pages, edges, lim["target"]), WINDOWS))
    except (RuntimeError, subprocess.TimeoutExpired) as e:
        print(f"nothing measured: {e}", file=sys.stderr)
        return 2
    finally:
        shutil.rmtree(work, ignore_errors=True)
    windows = [f"{w}x{h}" for w, h in WINDOWS]
    measured = {name: run["pages"] for name, run in zip(windows, runs)}
    result = judge(measured, lim)
    for name, size, run in zip(windows, WINDOWS, runs):
        if tuple(run["inner"]) != size:
            result["unchecked"].append(f"{name}: not checked at this size: the browser drew {run['inner'][0]}x{run['inner'][1]}")
    print(report(result, lim, windows))
    if args.json:
        Path(args.json).write_text(json.dumps({**result, "measured": measured}, indent=1, ensure_ascii=False), encoding="utf-8")
    return 1 if result["violations"] else 0


if __name__ == "__main__":
    sys.exit(main())
