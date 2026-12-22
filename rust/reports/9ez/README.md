# Deterministic surface motion and rank output

[317841](initial.tsv) and [317845](frames.tsv) compare seven
[inputs and reference results](../../tests/fixtures/surface_add/single).
The solver is unchanged from [9ey](../9ey/README.md). The driver
revisions are `03b6f41425f4310b0da6e3329525f6407cbc64ca` and
`2e00ad1c77f6e7e0848ee95e5b43f8bad6cb4e78`. Each job builds the
serial, Rayon, MPI and hybrid executables from the same Git archive.
Run the [PBS commands](../../TESTING.md#single-rule-competition-and-carrier-motion)
to reproduce these checks.

| Run per job | Segments | Coverage |
|---|---:|---|
| Serial | 30 | Direct, prefix, native and marked suffix, v8 and original C++ |
| Rayon | 7 | Four threads |
| Open MPI | 37 | One, two or four ranks. Replicated and local motion |
| MPI with Rayon | 21 | Two ranks with two threads, or one rank with four threads |

Each job has 65 worker comparisons against serial output. A two-rank
checkpoint at step 2 resumes on four ranks and on one rank with four
workers. A hybrid run also imports the marked serial output. A separate
planar case checks the v8 native file and unmarked C++ import on four
ranks. Both preserve the original printed coordinates and MT state.
Each native continuation matches its uninterrupted terminal file.

* 317841 retains the original output schedule. One CIF frame is
  available per case. All 2,948 files are included in the comparison
  inventory.
* 317845 sets pdbWrite to 1 except for the two existing external input
  files that require their original model. It checks all 77 merged
  frames by particle ID and site, including 3,696 coordinate triples
  within 0.000501 nm per printed axis. It also verifies the rank-local
  copy counts and histograms against serial totals. This job has 4,047
  files in the inventory.

MPI uses the deterministic solver and the shared carrier stays in the
serial event order. These comparisons exercise the local motion flag,
serial exchange and distributed output of that solver. The spatial
ensembles and scaling requirements in [#101](../../PLAN.md#issue-101-work-list)
retain their own acceptance criteria.

## Contact replay and serial controls

The [32 earlier contacts](contacts.tsv) on
`71a3423d2c5209123b0be45f2ef471a3076fba45` reproduce the corresponding
[9es](../9es/README.md) rows exactly. 317789 supplied 16 completed planar
cases. 317824 and 317825 ran the two spherical groups separately. Once
those results were saved the overlapping remainder of 317789 was stopped.
Its last log line alone does not establish completion. The archive checker
uses exactly the two planar groups from that job. 317825 exits 1 at the
strict six-of-eight assertion. All 32 counts and MT streams agree.
The remaining XYZ differences on the return to C++ are planar seed 1
at step 4 and spherical seeds 832 and 23 at steps 9 and 3 under #183 and
#181 respectively.

317846 and 317847 use `e6151071f95727cf448925527ca2d6fbdfb3e7a5`.
684 serial checks and 593 functional tests pass, with overlapping
coverage. 317849 confirms all tables, 6,995 files, merged rank frames,
both native branches of each contact case and the test totals.
