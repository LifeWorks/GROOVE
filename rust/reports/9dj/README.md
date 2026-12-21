# P9 · Competing point reactions on spatial owners

The opt-in distributed mode at `f39b6366670d7920faa26f11d452d748bf3bca8b`
uses the same unordered type lookup as the serial point kernel.
[Replay commands](../../TESTING.md#distributed-pair-competition) include
both the original single-rule fixture and the new owner checks.

## Model and ownership

The [eight-point input](../../tests/fixtures/pair/distributed_many.inp)
has A–A, R–A and R–R contacts with radii 1, 2 and 3.5 nm. A–A stays
bound, R–A has a finite off probability and an isolated R–R releases at
the next step. Tests also reverse rule order and omit R–R. Each owner
queries the largest cutoff and then uses the matching rule for the
actual encounter, trial displacement, capture, release and overlap
retry. Proposals across different rules share the same endpoint vote.
The two endpoint IDs identify the rule without an extra exchange.

Type counts are fixed. Particle IDs occupy contiguous ranges in template
order. On resume a rank resolves the type of a distant encounter partner
from these ranges without loading another rank's particle list. The
original NRDS v1 shards retain the encounter distance and weight.

## Evidence

- Jobs 317260 and 317261 passed 602 serial workflow tests and 513
  release functional tests, with overlap between the suites. PBS 317259
  reproduced the [16 original results](domains.tsv) from 317020 exactly.
- PBS 317262 with driver `cbd3886` checked [132 runs](rules.tsv) across
  three inputs, four seeds and eleven configurations. It reconstructed
  first-step probabilities and priorities, active bonds, migration and
  local counts. Uniform grids also had independent owner and ghost checks.
  Motion and saved histories matched one rank across grid directions,
  hybrid workers and rebalancing. Restarts used steps 1, 8, 16 and 24
  and included both larger and smaller teams. The reversed declarations
  matched the three-rule trajectories. The sparse control formed no R–R.
- PBS 317266 at `68f82a5` replayed the checker over 3,396 frames and 113
  stored encounter records. The frame count includes repeated layouts
  and restart boundaries. Each of the four seeds contributes once to
  each row below, on the uniform four-rank 2×2×1 grid.

| Rules | Proposals | A–A | A–R | R–R | Cross-rank captures | Releases | Dimer migrations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| All | 121 | 4 | 39 | 65 | 80 | 97 | 41 |
| Omit R–R | 51 | 4 | 40 | 0 | 17 | 33 | 49 |

These high-rate controls test distributed execution. See
[9dk](../9dk/README.md) for the separate statistical experiment.
