# Ninth common revision after maintenance

Use `c8784b2ac791112439c9d98d45d93a3d12d8a158` for all production
solvers and drivers. The [plan](plan.tsv) freezes 495 jobs and the
[reference list](references.tsv) specifies additions or replacements
to the first 414 tables. Compare 784 tables in total. Record the
[extra P0–P11 assignments](additional_priorities.tsv) before starting.
Select from maggard, craven, capybara, kevlishvili and zeke using live
free resources and backlog. Preserve interruptions separately from
the final receipts and keep each original comparison decision intact.

* Replay the [eighth round](../9oa/README.md) unchanged. Both archived
  strict comparisons returned 1 for `9lt_plane_multi` alone. For this
  new comparison only, use the [isolated #359 result](../9ow/after.tsv)
  verified against [all five builds](../9ow/README.md). Retain the
  other 711 references, 17 timing and placement normalizations, four
  two-node jobs, 16 expected nonzero exits, and #208. Preserve the 259
  interval rows including 14 alternative references to the same draws.
* Verify 892 serial, 780 release, 59 spatial, 45 plane, 13 compartment
  and 9 paired movement tests where selected. The selections overlap.
  The earlier 9oj and 9ok jobs ran eight paired tests before adding
  the rotational case. Keep the 9lm, 9oj and 9ok translation records.
  Include [9os](../9os/README.md) and [9ot](../9ot/README.md) for
  rotations on dense and empty slabs.
* Add [9ny](../9ny/README.md), [9nz](../9nz/README.md),
  [9ob](../9ob/README.md) and [9oc](../9oc/README.md) for added
  routes and changed rates. Include the [added residents](../9of/README.md)
  and [same-side pairs](../9oh/README.md) after repartition.
* Include the planar start permutations of [9om](../9om/README.md)
  and [9oq](../9oq/README.md), then [9pe](../9pe/README.md) with a
  common product from disjoint origins. Repeat the [9on](../9on/README.md),
  [9oo](../9oo/README.md), [9pf](../9pf/README.md) and [9pg](../9pg/README.md)
  worker and regional tests.
* Check the [22 serial origins](../9ov/README.md), [two-pass state
  trials](../9ox/README.md), [deterministic workers](../9oy/README.md),
  [fixed points](../9pc/README.md) and [variable populations](../9pk/README.md).
  Keep #386, #388 and #389 separate. The corrected drivers for #383,
  #387 and #390–#392 are part of the candidate.

Before submission, run the PBS prepare check and the 9oa Git replay.
Use `python3 -B rust/tools/round_review.py 9pa --ledger --partial`
and PBS partial comparisons between batches. Complete the strict
review on PBS and repeat it on PBS from the committed Git archive.
