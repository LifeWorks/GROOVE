# P8–P10 · Explicit planar and mixed point reactions

The spatial solver at `4cc3e60f7fd09c8eb216af25262609db37921473`
uses the same planar encounter table as serial Rust. A mixed pair uses
the bulk kernel with the serial half-space rate conversion. A planar
member fixes z and limits bound motion to x and y. The dimer diffusion
coefficient is rounded after combining the two drags. The free points
keep the template coefficients.

317865 and 317866 passed 686 serial and 595 functional checks with
overlapping coverage. 317867 and 317868 ran on
`1d5f977cd0acf3321d18b929a279647f96b59916`. Each covers four seeds,
three inputs (original, reordered, and tenfold lower on rates) and
eleven configurations. The flat case has three competing rule types.
The mixed case permits only soluble A binding to planar R. The reference
rules still require centered stateless sites and intrinsic rates.

| Observation | [Flat](flat.tsv) | [Mixed](combined.tsv) |
| --- | ---: | ---: |
| Segments | 132 | 132 |
| Frames | 3,396 | 3,396 |
| Free point moves | 11,788 | 19,354 |
| Accepted moves after retry | 1,034 | 182 |
| Captures | 1,057 | 571 |
| Releases | 897 | 494 |
| Retained dimer moves | 5,208 | 2,314 |
| Wall reflections | 60 | 228 |
| Cross-domain captures | 316 | 141 |
| Cross-domain capture, transfer and release | 54 | 42 |
| Empty rank frames | 2,061 | 843 |
| Histories in restart shards | 532 | 278 |

Counts include repeated layouts and continuations. The independent
[pose calculation](../../pbs/domain_planes.py) reconstructs capture
contraction, retries, free displacement, reflection and bound translation.
The largest endpoint error was under 7.106e−15 nm. See the
[flat](flat-motion.tsv) and [mixed](combined-motion.tsv) motion records.
Original and reordered input agree on frame, event and history digests.
Resolution changes include restarting from one update, and 4→1,
4→2 and 2→4 rank changes. The full four-rank x/y runs include 15
and 13 complete cross-domain cycles.

317871 replayed all raw trajectories. 317876 and 317877 gave the same
tables after the [coordinate change](../9fd/README.md) in #206.
317869 also rechecked 9fa and 9fb. See [replay instructions](../../TESTING.md#distributed-planar-and-mixed-point-pairs).
