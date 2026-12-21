# Independent switches on spatial owners

Solver `a9d88e3` extends the experimental fixed-population box mode to
centered single-site point types with independent state changes. Selection
shares the serial rule order. Channel 3 uses the seed, absolute step,
point ID and zero. A successful switch leaves that particle stationary.
The halo and migrating body carry its updated site index. No new global
draw or position exchange occurs.

PBS 317299 ran `3a2d359` with driver `266f409`. The [matrix](states.tsv)
crosses five inputs, three seeds and eight layouts. Twelve points start
in mixed states on two templates plus a third unmarked type. The driver
independently evaluates all draws, polar normal samples, reflections and
state-specific counts. It checks stationary positions at successful
switches, the merged observations against the event history and each
NRDS v2 group's IDs, positions, states and cumulative counts.

- 120 segments include 2,160 frames, 5,610 state changes, 3,007 owner
  changes and 447 empty rank frames. The maximum Euclidean coordinate
  difference from the independent replay was 2.67e-15 nm or less.
- No labels, distinct labels with a shared forward counter, and a single
  label yield identical paths. The latter starts at five because the
  first declaration returns type C to its first state. Zero rates give
  zero changes. Saturated rates give nine edits per step.
- 285 manifests and 780 shards include four-to-two and one-to-four
  continuations. The zero-step replay includes one snapshot.
  Stateless inputs retain v1. Previous ranks contribute their counters
  once per shard, independently of the new particle layout.

[Issue 154](https://github.com/LifeWorks/GROOVE/issues/154) added missing
test sources to the isolated space archive. PBS 317293 passed 11 tests
and reproduced all 93 MPI contract rows across one to sixteen ranks.
317295 repeated the previous migration and shard checks. 317296 passed
519 functional tests. 317294 stopped at the new test's array grouping
under strict linting. [Issue 155](https://github.com/LifeWorks/GROOVE/issues/155)
was fixed in `3a2d359`. 317298 passed 608 serial tests. 317304 at
`fc3fefe` verified the original jobs and archived hashes. See [commands](../../TESTING.md#independent-owner-states).
