# Compare local challenge recordings

**Status: current** · checked against the code 2026-12-27

```text
pulse verify challenges DB --lab LAB --solution SOLUTION [--since FILE [--offset N] [--limit N]]
```

The command opens an existing verification database read-only and uses its
validated editorial history. The lab and solution select the exact recording
stream. The output always includes a versioned `cut` containing the store
identity, scope, recording sequence and prefix digest. The cutoff reflects
the current database read. It does not record a visit or save a file for you.

With no `--since`, `comparison` is null. Save the cut or the entire response
if you want to use it as an explicit review point. The `--since` file must be
a regular JSON file no larger than 4 MiB. The reader accepts either a bare
cut or the command response that contains it. A different store or scope,
an unavailable prior sequence, and a divergent recorded prefix produce
an error. A copied database can continue a comparison if its store identity,
scope and prior prefix all match.

With `--since`, the result includes `after` and `through` recording
sequences. Counts cover every reported challenge chain by state. The page
uses ascending latest-head recording sequence and contains the zero-based
offset, limit, total row count and next offset. The default limit is 25,
with a permitted range of 1–100. An offset at or beyond the end returns an
empty page. Pagination options require `--since`.

Each row contains the stable link key, status, effective role, accepted
record identifiers and hashes, and the IDs, recording sequences and roles
of its relevant heads. The output omits claim text, editor, reason, raw
observations and local input paths. An effective role of null indicates a
withdrawal. Use the exact IDs in `verify history` to inspect editorial
rationale or the accepted record in the verification desk.

`new` and `updated` describe changes in editorial recording. A former
challenge can be `removed`, and activity raised and cleared entirely
between review points appears as `transient`. The output does not assess
the underlying claim, infer a measurement, or apply an imported journal’s
clock. Store contents can change between invocations, so page navigation
refers to each response’s reported cut. [Challenge design](RESEARCH-CHALLENGES.md)
