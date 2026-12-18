# Icons

Lucide icons, drawn as SVG by `ui/src/icons.rs` (`Icon`, `paint`).

- Source: https://www.npmjs.com/package/lucide-static (`icons/<name>.svg` from the package tarball)
- Version: lucide-static 1.94.0
- Licence: ISC for Lucide, text in `LICENSE` (copied from the package; it also holds the MIT notice for the icons derived from Feather)
- The SVG elements (path, circle, line, rect, polyline) are copied into `icons.rs`; nothing from the package is run. The stroke is `ICON_STROKE` (2.25 on the 24 grid, 1.5 px at 16 px) instead of Lucide's 2.

Used icons, one per concept (a test keeps them unique):

- `inbox` (queue, `Icon::Queue`)
- `history` (history, `Icon::History`)
- `share-2` (relations, `Icon::Relations`)
- `panel-right` (inspector, `Icon::Inspector`)
- `file-search` (evidence, `Icon::Evidence`)
- `folder-tree` (explorer, `Icon::Explorer`)
- `flask-conical` (labs, `Icon::Labs`)
- `folder` (projects, `Icon::Projects`)
- `git-commit-horizontal` (head, `Icon::Head`)
- `folder-open` (open, `Icon::Open`)
- `keyboard` (help, `Icon::Help`)
- `circle-help` (questions, `Icon::Questions`)
- `circle-dot` (tasks, `Icon::Tasks`)
- `scale` (decisions, `Icon::Decisions`)
- `quote` (claims, `Icon::Claims`)
- `repeat-2` (iterations, `Icon::Iterations`)
- `book-open` (sources, `Icon::Sources`)
- `triangle-alert` (conflicts, `Icon::Conflicts`)
- `lightbulb` (hypotheses, `Icon::Hypotheses`)
- `microscope` (findings, `Icon::Findings`)
- `database` (datasets, `Icon::Datasets`)
- `beaker` (experiments, `Icon::Experiments`)
- `search` (search, `Icon::Search`)
- `chevron-right` (chev, `Icon::ChevronRight`)
- `chevron-down` (down, `Icon::ChevronDown`)
- `plus` (plus, `Icon::Plus`)
- `arrow-up-right` (out, `Icon::ArrowUpRight`)
- `circle-slash` (alert, `Icon::Alert`)
- `target` (target, `Icon::Target`)
- `check` (check, `Icon::Check`)
- `link` (link, `Icon::Link`)
- `layout-grid` (grid, `Icon::Grid`)
