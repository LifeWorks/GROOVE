# Rigid turnover in a reflecting sphere

The spherical branch of the single-template bulk assembly model now accepts
whole-body sources and sinks. The rate calculation uses the sphere volume.
A new body keeps the declared initial states and has to fit with all of its
sites inside the sphere. State-dependent loss still acts on free matching
bodies. The existing native layouts, signed observations and serial RX1
record carry through both split points. Other restrictions on the template,
reaction channels, transitions and release coupling still apply.

Solver `b03a1414dc527bdaef4387aae10cf60d3bcfed21` introduced the feature.
The [test driver](../../pbs/wide_population.py) uses
`9db45bcaa010461e97baa0b4b4d06cfccc6d800c` for the independent runs on
`6465d131cf84111e153cb7224f323a49d6ac934d`. See the
[commands](../../TESTING.md#spherical-rigid-turnover) and [offline checks](check.py).

## Native and RX1 paths

Each of the five [schemes](histories.tsv) includes three site counts
(3, 4, 7), four source and removal choices, four seeds and two switch rates.
Job 318508 uses distinct labels, 318510 omits labels, 318511 shares the
source and sink label, 318512 shares it with binding and 318513 also includes
the switch. Each scheme records 438 creations and 27 removals. Motion,
final coordinates, counts and random state agree across schemes in all
96 histories. Each frame is checked against its live population. All
125,885 printed centers and site positions were inside 160 nm. The largest
radius was 159.9444284947 nm.

For all 480 runs the step 1 and 3 native splits end at the direct snapshot.
The 960 serial exports read back into Rust match the restored copy numbers,
observations, final coordinates and random state at each remaining step.
The labelled series are reconstructed from allocated IDs, species and
bonds. The unlabelled run must have an empty observation file.

## Independent comparisons

The 316507 box executable and its state diagnostic stopped on the first
spherical model in 318498 and 318499. The established soluble-sphere
control 311745 produced 18 complete rows in 318503. It did not supply the
next reference history, 3-loss-17-0, tracked in
[#232](https://github.com/LifeWorks/GROOVE/issues/232). Retain this
limitation for the loss and replacement cases.

Job 318509 uses 311745 for the [48 source-only cases](reference.tsv).
The 16 overlapping creation rows agree with 318503. All final coordinates,
per-step RNG records, observable series and exported labels agree.
The U and P names below refer to the last site of each new body.

| Source | Copy numbers | Import at 1 | Import at 3 | Return at 1 | Return at 3 |
|---|---:|---:|---:|---:|---:|
| U | 24/24 | 24/24 | 24/24 | 24/24 | 24/24 |
| P | 0/24 | 6/24 | 0/24 | 0/24 | 0/24 |

The first differences in the P counts occur at step 1 for 18 cases and
step 2 for six. Keep the [#105](https://github.com/LifeWorks/GROOVE/issues/105)
comparison separate from the [box study](../9fy/README.md).
318506 reproduces the full 96-row 318225 box result.

## Verification history

318496 and 318497 first exposed an overly strict comparison of offsets
reconstructed from absolute serial coordinates (#231). The native comparison
remains exact. Only serial coordinates use the existing tolerance below
1e−12 nm. 318500 exposed a shadowed variable in the test driver (#230).
318504 and 318505 then passed 721 and 623 checks with overlapping coverage.
318514 collected the raw results. 318515 independently ran the checker over
the original job directories.
