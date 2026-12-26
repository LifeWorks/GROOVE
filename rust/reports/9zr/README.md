# W09 · Surface switch reachability

PBS 369522 used the unmodified solver from 316507. The driver adds the cluster switch and requests an RNG stream on existing trajectories. [Raw counts and exits](scope.tsv) and [original inputs, logs, trajectories, counts and serial cuts](reference.zip) retain all five cases.

- #503. Implicit box and sphere returned 12 count rows each, including the duplicate endpoint, with capture and release. There is no second real body in either contact graph.
- #504. Fast membrane localization alternated A–M binding at odd steps and release at even steps.
- #505. The contest has two soluble catalysts, one planar U target and a single P after step 1.
- The 2D point control again reached the 45 s process limit. Status 124 is assigned by the wrapper. No completed reference on that path.

Rust at 1c7dcf50 rejected each input before stepping. The zero job status records complete data collection only. Use `rust/pbs/surface_replay.pbs` to check the four completed originals.

Plain-text log copies omit trailing spaces. [Original bytes](original.zip) are retained.
