# Planar capture and the virtual surface site

A rod approaching the lower wall has two 0.1 nm legs. At capture the
serial reference orients the rod and translates both absolute sites
about the shared mass center. The carrier has a distinct horizontal
position on the first step. Rounding a reconstructed offset lost the
last printed digit of B's tip in [#193](https://github.com/LifeWorks/GROOVE/issues/193).
The [planar motion](../../src/angles/rod/plane.rs) now retains the
absolute pose and the moving carrier for these non-spinning rods when
`--serial-neighbors` is enabled. The same v41 wrapper used for the
sphere carries the older layout number. The original v10 files remain
readable.

[317691](cycles.tsv) uses solver `a505c6117c941bd6aeb2f141d32ba2dd2ddc7819`.
The [fixture](../../tests/surface_add.rs) checks the printed B site and its
parent center on step 9 after cuts on steps 1, 4 and 7. In the box,
all 24 continuous runs, all 72 imports in each direction and all 72 own
serial reads now agree through the last recorded coordinate, including
the carrier. There are 724 captures, 595 releases and 488 repeat
captures. The original C++ event file omits all 724 planar captures
([#191](https://github.com/LifeWorks/GROOVE/issues/191)). All 595 releases
are in the same order.

The sphere rows are identical to [9er](../9er/317670.tsv). Altogether
there are 144 native cuts with identical final bytes, 144 replays of
earlier v10 files and 144 exact C++ to Rust imports. C++ returns match
all 144 C++ self restarts. [#194](https://github.com/LifeWorks/GROOVE/issues/194)
remains the only unequal printed return compared with uninterrupted
output, giving 47/48 strict histories and exit 1. See 317699 for the
first independent reconstruction.

## Regression controls

* 317679 replays all [32 contact cases](contacts.tsv) with the 9er
  solver. Both spherical seed-99 cases now agree, including the
  unmarked imports. 317706 and 317708 replace the 16 [planar cases](planar.tsv)
  after #193. All 32 continuous and unmarked runs agree on counts,
  coordinates and MT states. Both branches still reproduce the three
  known return differences, box-1.35-1 at step 4 (#183) and
  sphere-1.8-832 and sphere-1.8-23 at steps 9 and 3 (#181).
  The last two planar groups scored 7/8 and 8/8. With the unchanged
  spherical groups the strict score is 29/32.
* [15 controls](regression.tsv) compare 9er and 9es with the earlier
  exchange, sequence, fresh run, rate, prefix and explicit cluster
  tables. Only layout and native digest fields can change. #179 still
  gives 50/64 rate and 22/32 prefix histories with the original binary.
  Both diagnostics agree in all histories.
* 317692 and 317693 exposed one stale test for the v10 header.
  `bef2244` corrects the test and preserves the XYZ and MT assertions.
  317702 and 317703 on `d87fbbee9c10e0b47cc7f44a71acd6c1f4f25738`
  passed 677 serial checks and 586 functional tests. Their coverage
  overlaps. 317725 on `1ecd69145f518c2cd8e958f52f0a4b5e01a90dad`
  verified these controls and the original 9eo evidence from raw files.

Run [the recorded checks](../../TESTING.md#planar-carrier-and-contact-replay)
to review the tables or repeat the raw reconstruction on Kodiak.
