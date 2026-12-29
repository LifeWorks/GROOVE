# System and model file contracts

[PBS receipts](receipts.tsv) · [Reference control](case.py) · [Installed check](../../../python/tests/pyobjects.py)
· [Implementation](https://github.com/LifeWorks/GROOVE/commit/52235a4dba96925a027a00b1c69f25366646ddc2)

The controls use a mathematical cube from the published tests and a
[synthetic six-point file](geometry.pdb.txt). No network lookup is involved.
The reference and integrated package are both pinned to ioNERDSS 2.2.5.

| Job | Run and disposition |
|---|---|
| [378379](378379.log.txt) | The [original cube JSON](cube.json) cannot be read with `System.from_json`. The encoder writes a type name, while the decoder asks for three separate attributes. The interface instance uses `coord` where the decoder expects `absolute_coords`. The test also completed the local file and alignment controls before exiting 1. |
| [378381](378381.log.txt) | [Local record](local.json) loaded as `A-A` with zero center and no type despite an apparently valid summary. The [cube files](input.sha256) checked, ran to iteration one with seed 123 and produced [counts](cube_counts.csv) with GROOVE from 378370. The local center-only template failed validation, accounting for exit 1. All 82 frozen registry, units, coordinates and string tests passed. |
| [378382](378382.log.txt) | The original C++ program from 375889 at 8159fc90 also did not complete a simulation with the [same files](local.sha256). Retain the nonzero exit. The receipt and file identities are provided here. |
| [378383](378383.log.txt) | The installed GROOVE wheel passed all five contracts. Source files remained unchanged. |

## Acceptance

* M04 uses `groove.load_system` and `groove.system_from_dict`. Check that
  serializing the restored object exactly reproduces the input dictionary,
  the summary and the validation report. Check registry object identities
  and all coordinates. The [reader](../../../python/python/groove/model/records.py)
  uses explicit owner records and preserves underscores. It rejects
  unresolved and ambiguous links. [#663](https://github.com/LifeWorks/GROOVE/issues/663)
  and [#664](https://github.com/LifeWorks/GROOVE/issues/664) concern the
  integration. Calling the upstream class method directly still reproduces
  both original problems.
* M05 compares the existing cube, its ten rules, four ordered site names,
  two-file inventory, parser result and short run. The handoff test does
  not establish an independent long-time physics conclusion.
* M06 checks settings and uses the standard local file API. The stored
  center equals the arithmetic mean divided by 10 for Å to nm to the
  precision of the source's single-precision coordinates (relative 1.2e−7).
  The JSON round trip itself must be exact. A file with only a center is
  useful for inspection and cannot run in these solvers. The actual
  [GROOVE preflight](../../../python/src/model.rs) reports the path and
  missing site. No site is added implicitly.
  [#665](https://github.com/LifeWorks/GROOVE/issues/665)
* M07 checks separate [target coordinates](target.json) and three export
  files without touching the first deck. A known rigid rotation and shift
  gave RMSD 1.84945e−15 nm, below an absolute 1e−13 nm bound for the small
  coordinates and binary64 decomposition. A perturbed point yielded
  0.3121122997804064 nm, matching the independent norm within 1e−14 relative.
* M08 covers native records, two independent graph enumeration methods,
  parameter decoding, units, vector operations and string distance, with
  the explicit external helpers retained as optional dependencies.

Originals remain in `target/pbs/<job>.bcm11`. The portable records shorten
machine paths and normalize final whitespace. The original six-point file
is stored here with a text suffix. `pyobjects` re-creates it verbatim.
