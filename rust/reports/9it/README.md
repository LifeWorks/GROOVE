# Restoring canceled contact histories

[335448](335448.log.txt) failed the strict contact check in
[9ir](../9ir/protocol.md). The correction for #276 had discarded a
reactant history when a *contact* proposal was canceled. Previously
only tentative free changes before the contact scan needed this rule.
335531 on `aea1d91` reproduced [#278](https://github.com/LifeWorks/GROOVE/issues/278)
on seed 17. The four-rank checkpoint at step 2 was already missing the
encounter. At step 8 the original survival weight was 0.301716443853224
and the incorrect run recorded 1.095909539896592, even though every
saved pose agreed. See the archived [reference](331959),
[failure](335448) and [corrected continuation](335535).

`2b2fcae` keeps the original reactant history after a canceled contact
on either endpoint. It still retires a tentative free change before
the scan. 335537 passed 766 serial tests and 335539 passed 660 functional
tests, with overlap. [The ten tables](../9is/review/contacts.tsv) recover
the earlier 270 contact, 460 rate and 288 box addition segments exactly,
along with 192 coupled segments and the three 128-segment pairs of
planar comparisons after #276. Steps 2 and 8 match 331959 byte for byte.

## Additions

[All six corrected tables](../9is/review/geometries.tsv) match the 1,584
segments of 9ig, including the 288 box additions above. The difference
from 9ir affects 30 box segments and 22 sphere segments. The other
four geometries are unchanged. Review 335690 failed its initial
assumption that only history fields changed. The four sphere segments
with different trajectories all use the same contact, seed 17, in
direct, full, staged and restarted layouts. The first different
[merged frame](geometries/sphere/335616/merged.tsv) is step 6. E21
binds B1 at step 7 in 332208 and 335616. In 335558 it bound C10 at
step 8. By step 10 the corrected trace contains one more bond event
and one more break. Both saved checkpoints and all archived events,
counts and observables of the corrected run match 332208.

[335706](review/335706.log.txt) applies the stronger per-pair comparison
from [#280](https://github.com/LifeWorks/GROOVE/issues/280) to the
existing runs. It detects the old `plain` mismatch at seed 5, step 9,
then passes all six corrected geometries. 335714 found the archive
omitted the files named with the ignored .dat suffix
[#281](https://github.com/LifeWorks/GROOVE/issues/281). The nine files
are stored unchanged as .dat.txt. 335726 verified the restored archive.

```bash
python3 -B rust/reports/9it/check.py | diff -u rust/reports/9is/review/contacts.tsv -
python3 -B rust/reports/9it/geometries/check.py | diff -u rust/reports/9is/review/geometries.tsv -
```

Preserve the original 9ir result when reviewing all later revisions.
