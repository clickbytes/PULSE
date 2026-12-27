# Read the research inbox from the CLI

**Status: current** · checked against the code 2026-12-27

```text
pulse verify inbox DB --manifest FILE --map FILE [--study ID] [--status work|decision|blocked|recorded] [--offset N] [--limit N]
```

Supply an existing local verification database, a solution manifest, and its
folder or Git mapping. The command opens SQLite read-only and applies the same
database path guard as the handoff CLI. An invalid snapshot returns an error
identifying the failed source. Legacy databases report unavailable sources with
a false availability flag and have a null store ID. Reading them leaves the
schema version unchanged.

The JSON response carries the store ID, lab and solution scope, mounted
manifest hash, and source availability. Use `--study` with an exact research
node ID from the mounted solution. Unknown IDs and groups are errors. Omitting
the study includes all groups from the mounted solution. A null study on a row
means its study is unavailable. A database can contain work for several
solutions, so an empty result applies only to the reported scope.

- `counts` covers the entire selected scope, including rows outside the
  selected status or page.
- `page.total` counts rows matching both filters. The zero-based offset
  defaults to 0, the limit defaults to 25 and accepts 1–100, and `next_offset`
  is null on the last page or an offset beyond the matching rows.
- `rows` contains stable keys, statuses, source availability and exact record
  IDs and hashes. The output omits raw inputs, handoff payload values, actor
  and reason text, and local paths. A blocked row uses a fixed reason code.
  Inspect its exact record in the owning workflow for the full context.

An exact source matches the mounted frozen pin. Changed and missing sources
retain their recorded identifiers. A frozen check can still have execution
work when the current source has changed. Each invocation reads current local
work, so edits between page requests can shift results.
