# Independent surface additions and rate edits

[acbff6b4](queue.tsv) distinguishes new channels from edits in
[apply_additions](../../src/input.rs). These are the two previously
rejected declarations in [9xu](../9xu/README.md).

- [367736](367736.log.txt) passed the [rod case](../../tests/surface_add.rs)
  and all 43 surface-addition tests. The A-C channel joins existing A-B
  and B-C channels on a four-particle parent. Check the live surface
  bond, existing channel IDs, particles, generator and counters, switch
  off the new reaction and continue through step 14 including native and
  serial-format reloads.
- [367735](367735.log.txt) passed the [plane case](../../tests/coupled/plane_rates.rs).
  A U to P conversion precedes the new P to Q declaration by the same
  catalyst. [Restoration](../../src/checkpoint.rs) credits the original
  label on entering the multi-label representation. The edit preserves
  the generator and poses. The pause holds P and the enabled continuation
  reaches Q. Both labels then read one.
- The larger coupled module exited **101** with 346 passes, 41 existing
  ignores and one stale expectation for a nested guard (#477). Keep
  that result. See [9xx](../9xx/README.md) for the separate follow-up
  and [9xw](../9xw/README.md) for the plane ownership test.
