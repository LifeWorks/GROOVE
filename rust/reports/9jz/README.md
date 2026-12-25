# Two types with independent removal rules

The [five runs](queue.tsv) used solver `2c3ab1b` and driver
`e9f65da`. The [box](box.tsv) and [sphere](sphere.tsv) account for
96 distinct Rust histories. Restoring either native or exported RX1
at steps 2 and 6 passed all 192 continuations for each format.
The driver also checked every resumed generator, the final member IDs,
observations, counts and coordinates. Other reference builds reused
the same 48 box histories. Spherical removal stays Rust-only under #232.

The [summary](summary.tsv) keeps the two exchange directions separate.

* The original and diagnostic box controls each agree on 16 of 48
  fresh starts, including header, counts, generator and final coordinates.
  When importing from C++, Rust matched all 11 usable original cuts
  and all 19 usable diagnostic cuts. The remaining original cuts
  required RX1 (81) or were refused (4). The remaining diagnostic cuts
  required RX1 (77). Preserve #105, #106 and the untagged #164 difference.
* On returning Rust output to C++, 38 of 96 original continuations
  and 48 of 96 diagnostic continuations matched. With the
  [tracked order](../9jx/README.md), these rose to [48](tracked.tsv)
  and [96](tracked_diagnostic.tsv). No previous match was lost.
  The driver checks that the other fields stay identical for each build.

Recount from Git with
`python3 -B rust/reports/9jz/check.py | diff -u rust/reports/9jz/summary.tsv -`.
See the [protocol](protocol.md), [PBS receipts](receipts.tsv) and
[controls](../9jy/README.md).
