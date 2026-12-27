# NERDSS follow-up status

## 2026-12-27 UTC · 0.2.0 audit in progress

| Upstream line | Last inventoried commit | Compatibility claim |
|---|---|---|
| master | `8159fc90acb159941f596a2b47c04492925f24e6` | [Frozen original scope](FINAL_ACCEPTANCE_REPORT.md) |
| nerdss-optimized-1.3 | `bf0eccd433ae5d41d0487558a9dba50c69e00946` | Reviewed as the ancestor of 1.4 |
| nerdss-optimized-1.4 | `64827a11f86a2fa13a4e40499dbbb7d33f4d6f41` | [Incremental scopes only](UPSTREAM_COMPATIBILITY.md) |

The 1.3 reference tag is `nerdss-optimized-1.3-ref-2026-10-24`. The
[inventory](reports/9acl/README.md) covers the 415 commits through the
1.4 tip. No general 1.4 compatibility claim follows from this inventory.

All [three reference builds](reports/9acl/receipts.tsv) passed. The serial,
MPI and legacy executables are under the 376070, 376071 and 376072 PBS job
directories respectively. Run `python3 -B rust/tools/upstream.py --check-git`
to verify the pinned history. Resume with the pending P0 and P1 entries
in the [register](UPSTREAM_TRACKING.tsv). See [review and recovery](UPSTREAM.md)
for updating a branch without losing the earlier comparison.
