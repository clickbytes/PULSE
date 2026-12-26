"""Click through the built mockup in a headless browser and list what does not answer.

    python tools/mockup_clicks.py [--model design/mockup/workbench] [--browser PATH]

The page is built into a temporary folder, a script is added to that copy and the result
is read from --dump-dom. The browser gets its own temporary profile and shows no window.
Exit code 1 when there are faults. Standard library only.
"""
import argparse
import html
import json
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mockup  # noqa: E402
import prototype_shots  # noqa: E402

# a page is a named shot, or a document that is opened by its command
PAGES = [("start", "start"), ("project", "project"), ("lab", "lab"), ("claim", "claim"), ("question", "question"),
         ("F-057", "result"), ("EXP-03", "experiment"), ("H-03", "hypothesis"), ("compare", "compare"),
         ("history", "history"), ("review", "review"), ("data", "datatype"), ("map", "graph"), ("help", "help"),
         ("formula", {"do": "open", "doc": "Formula"})]

SCRIPT = r"""
addEventListener('load', () => { try {
  const T = window.MOCKUP_TEST, job = @@JOB@@, out = { pages: {}, faults: [] };
  const all = (s, r = document) => [...r.querySelectorAll(s)];
  const done = new Set();
  let errors = [];
  addEventListener('error', (e) => errors.push(e.message));
  const logged = console.error;
  console.error = (...a) => { errors.push(a.join(' ')); logged(...a); };
  const fault = (page, what) => out.faults.push([page, what]);
  const open = (target) => {
    all('[data-scroll]').forEach((e) => { e.scrollTop = 0; e.scrollLeft = 0; });
    document.activeElement && document.activeElement.blur();
    if (typeof target === 'string') T.start(['shot', target]); else { T.start(['shot', 'claim']); T.run([target]); }
    errors = [];
  };
  const seen = () => JSON.stringify(T.snapshot()) + document.getElementById('app').innerHTML
    + all('[data-scroll]').map((e) => e.scrollTop + ',' + e.scrollLeft).join(';');
  const shown = (e) => e.getClientRects().length > 0;
  const name = (e) => (e.getAttribute('aria-label') || (e.labels && e.labels[0] && e.labels[0].textContent) || e.textContent || e.title || e.placeholder || '').trim();
  const where = (e) => (e.closest('.window-left') ? 'left' : e.closest('.window-right') ? 'details' : e.closest('.window-bottom') ? 'bottom'
    : e.closest('.editor-group-page') ? 'page' : e.closest('.window-icons') ? 'icons' : e.closest('.editor-group-top') ? 'tabs' : 'window');
  const label = (e) => where(e) + ' ' + e.tagName.toLowerCase() + '.' + (e.classList[0] || '') + ' "' + name(e).replace(/\s+/g, ' ').slice(0, 50) + '"';
  const broken = () => all('[data-mockup-error]').map((e) => e.getAttribute('data-mockup-error')).concat(errors, document.title.startsWith('ERR') ? [document.title] : []);
  const TARGETS = '.window-left [role=treeitem], .window-left button, .window-left .result-row, .editor-group-page button, .editor-group-page a, '
    + '.editor-group-page [tabindex="0"]:not(.term), [role=tab], .window-icons button';
  const NATIVE = 'button, a[href], input, select, textarea, summary';
  const FOCUSABLE = NATIVE + ', [tabindex]';
  // a click that rightly changes nothing: on what is already chosen, and "Fit" on a map that is already fitted
  const chosen = (e) => e.matches('.on, .selected, [aria-current=true], [aria-selected=true], [aria-pressed=true], [aria-checked=true]')
    || e.textContent.trim() === 'Fit';

  for (const [page, target] of job.pages) {
    open(target);
    const count = { clicks: 0, focus: 0, keys: 0 };
    out.pages[page] = count;
    broken().forEach((b) => fault(page, 'on opening: ' + b));

    // keyboard: names, order, ring, and Enter and Space on what is not a native control
    // the places are read before anything is focused: focusing scrolls
    const stops = all(FOCUSABLE).filter((x) => shown(x) && !x.disabled);
    const places = new Map(stops.map((x) => [x, x.getBoundingClientRect()]));
    let before = null;
    for (const e of stops) {
      count.focus++;
      if (!name(e)) fault(page, 'no accessible name: ' + label(e));
      if (Number(e.getAttribute('tabindex')) > 0) fault(page, 'positive tabindex: ' + label(e));
      if (e.getAttribute('tabindex') === '-1') continue;
      const r = places.get(e);
      if (before && where(e) === 'page' && where(before.e) === 'page' && r.bottom <= before.r.top && r.left < before.r.right && r.right > before.r.left)
        fault(page, 'Tab goes back up: ' + label(before.e) + ' -> ' + label(e));
      before = { e, r };
      e.focus({ focusVisible: true });
      if (document.activeElement === e && e.matches(':focus-visible')) {
        const s = getComputedStyle(e);
        if (s.outlineStyle === 'none' && s.boxShadow === 'none') fault(page, 'no focus ring: ' + label(e));
      }
    }
    for (const e of all('[role=tab]').filter((x) => shown(x) && !x.matches(FOCUSABLE))) fault(page, 'not reachable by keyboard: ' + label(e));
    for (const e of all('#app *').filter((x) => x.style.cursor === 'pointer' && shown(x))) {
      if (!e.closest(FOCUSABLE) && !e.querySelector(FOCUSABLE)) fault(page, 'not reachable by keyboard: ' + label(e));
    }
    const custom = () => all(FOCUSABLE).filter((x) => shown(x) && !x.matches(NATIVE) && x.style.cursor === 'pointer');
    for (let i = 0, n = custom().length; i < n; i++) {
      for (const key of ['Enter', ' ']) {
        open(target);
        const e = custom()[i];
        if (!e || chosen(e)) continue;
        count.keys++;
        const was = seen();
        e.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }));
        if (seen() === was) fault(page, (key === ' ' ? 'Space' : key) + ' does nothing: ' + label(e));
      }
    }

    // mouse: every target once, each from the freshly opened page
    open(target);
    for (let i = 0, n = all(TARGETS).length; i < n; i++) {
      open(target);
      const e = all(TARGETS)[i];
      if (!e || !shown(e) || e.disabled) continue;
      // the frame around the page is the same on many pages: each of its targets is clicked once
      if (where(e) !== 'page') { if (done.has(label(e))) continue; done.add(label(e)); }
      count.clicks++;
      const text = label(e), idle = chosen(e), was = seen();
      e.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
      broken().forEach((b) => fault(page, 'after ' + text + ': ' + b));
      if (!idle && seen() === was) fault(page, 'dead click: ' + text);
    }
  }

  // panels: the keys open and close them; a narrow window holds one side panel
  const has = (s) => all(s).some(shown);
  const press = (spec) => {
    const parts = spec.split('+'), key = parts.pop();
    document.dispatchEvent(new KeyboardEvent('keydown', { key, ctrlKey: parts.includes('Ctrl'), altKey: parts.includes('Alt'), shiftKey: parts.includes('Shift'), bubbles: true, cancelable: true }));
  };
  for (const [key, part, what] of [['F4', '.window-right', 'Details'], ['Ctrl+j', '.window-bottom .panel-body', 'bottom panel']]) {
    open('claim');
    const first = has(part);
    press(key);
    const second = has(part);
    press(key);
    if (first === second || has(part) !== first) fault('panels', what + ' does not open and close with ' + key);
    if (innerWidth < 1200) {
      if (!has(part)) press(key);
      if (has('.window-left') && has('.window-right')) fault('panels', 'two side panels at ' + innerWidth + ' px');
    }
  }
  const pre = document.createElement('pre');
  pre.id = 'clicks-result';
  pre.textContent = JSON.stringify(out);
  document.body.append(pre);
} catch (e) {
  const bad = document.body.appendChild(document.createElement('pre'));
  bad.id = 'clicks-result';
  bad.textContent = JSON.stringify({ pages: {}, faults: [['script', e.stack || e.message]] });
} });
"""


def run(browser, model, work, width, height, pages, tag):
    """One headless browser run over the pages; returns what the script wrote."""
    page = work / f"clicks-{tag}.html"
    job = json.dumps({"pages": pages})
    page.write_text(mockup.render_html(model) + "<script>" + SCRIPT.replace("@@JOB@@", job) + "</script>", encoding="utf-8")
    argv = [browser, "--headless=new", "--disable-gpu", "--no-first-run", "--no-default-browser-check",
            f"--window-size={width},{height}", "--virtual-time-budget=3000",
            f"--user-data-dir={work / f'profile-{tag}'}", "--dump-dom", page.as_uri()]
    res = subprocess.run(argv, capture_output=True, timeout=50, check=False)
    found = re.findall(r'<pre id="clicks-result">(.*?)</pre>', res.stdout.decode("utf-8", "replace"), re.S)
    if not found:
        sys.exit(f"no result from the browser for {tag}")
    return json.loads(html.unescape(found[-1]))


def main(argv=None):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--model", default=str(Path(__file__).resolve().parent.parent / "design/mockup/workbench"))
    parser.add_argument("--browser")
    args = parser.parse_args(argv)
    browser = prototype_shots.find_browser(args.browser)
    work = Path(tempfile.mkdtemp(prefix="pulse-clicks-"))
    try:
        # three pages to a browser run: one long script is cut off by the headless browser
        chunks = [PAGES[i:i + 3] for i in range(0, len(PAGES), 3)]
        with ThreadPoolExecutor(max_workers=3) as pool:
            parts = list(pool.map(lambda c: run(browser, Path(args.model), work, 1440, 900, c[1], f"w{c[0]}"), enumerate(chunks)))
        wide = {"pages": {k: v for p in parts for k, v in p["pages"].items()}, "faults": [f for p in parts for f in p["faults"]]}
        narrow = run(browser, Path(args.model), work, 1100, 800, [], "narrow")
    finally:
        shutil.rmtree(work, ignore_errors=True)
    faults = wide["faults"] + narrow["faults"]
    for page, c in wide["pages"].items():
        print(f"{page}: {c['clicks']} clicks, {c['keys']} key presses, {c['focus']} focusable, "
              f"{sum(1 for p, _ in faults if p == page)} faults")
    print(f"total: {sum(c['clicks'] for c in wide['pages'].values())} clicks, {len(faults)} faults")
    grouped = {}
    for page, what in faults:
        grouped.setdefault(what, []).append(page)
    for what, pages in grouped.items():
        print(f"  {what}  [{', '.join(dict.fromkeys(pages))}]")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
