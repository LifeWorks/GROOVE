# Implicit dimer restarts before planar association

Solver `4e1605fdfe04359c20cbf5e285ae19fd5ab0cd73`, validation scripts
`88e85e8`, serial reference
`8159fc9` with GSL, seed 123, PBS queue `kevlishvili`. See the
[example](../../README.md#implicit-dimer-restarts) and
[reproduction steps](../../TESTING.md#implicit-dimer-restarts).

## Results

**The original C++ executable reproduced the entire planar trajectory**
after restarting from all three step-1 pairs. The failure in the
[earlier solver](../a25ef3f7b344/README.md) is reproduced in that
archive. The corrected run used the original binary with its full
radial integration enabled.

- All 504 release tests passed. All 330 imports agreed with the
  uninterrupted reference in final printed XYZ and final GSL bytes.
  Every one of the 165 execution-mode checks passed.
- In 99 standard and 3 supplemental full C++ continuations, all
  three sources agreed on the final GSL stream and four tables.
  Complete trajectory files agreed in 100 of 102 comparisons.
  The two exceptions each changed one printed coordinate at one
  update for the independent Rust source. A converted C++ checkpoint
  reproduced the stock trajectory in all 102 cases.
- For `planar` restarted at 2, one x coordinate at 10 changed by
  4.19e-9 nm, also affecting the duplicate terminal frame and final
  XYZ. For `soluble` restarted at 2, a change of 3.93e-9 nm at 8
  left the final XYZ identical. The independent fresh run of `two`
  has one printed x difference of 4.02e-9 nm before rounding. See
  [the raw values](rounding.tsv).
- Only `near` at 2 preserved the uninterrupted C++ RNG after stock
  reload. This is separate from the agreement between writers.
  Keep the binary and text from the same update together.

## Why the early checkpoint matters

In `planar`, both four-site bodies attach on update 1 and join on update
2. A restart after the join bypasses its orientation calculation.
[Job 314879](../a25ef3f7b344/slow.tsv) tested the earlier checkpoint.
The stock reader produced the same draws, counts and observables with
all three sources, yet the first center after association was
`(-2.319760, -8.594666)` nm in the plane with the independently
generated file. Both the original and converted files produced
`(2.617167, 3.626011)` nm.

C++ rotates absolute site coordinates. The previous Rust implementation
rotated offsets about the center, losing the small out-of-plane component
of the binding leg at capture. At the following planar association the
stock reader chose the opposite sign for a rotation. This is visible in
the final positions despite the original difference being too small to
see in six-decimal XYZ.

The fix follows the absolute translation and rotation order during
capture for the fixed wide-site v10 case. It stores offsets in the
same native layout and keeps the earlier algorithms for rods, spheres,
single-rule surfaces and larger networks. The regression test checks
the full precision site heights before the join and the first center
after reimport. The existing snapshot version and model fingerprint
are unchanged. An already generated pre-fix serial file can retain
the old orientation sensitivity.

For the same 33 stock starting files, three final native snapshot
digests changed from `a25ef3f` to this version. Those cases are
`escape`, `crowded` and `soluble`. Their final printed coordinates and
GSL streams still matched across revisions. Use the same solver
commit for bitwise reproduction. All five modes within this revision
agreed for every case.

## How to interpret the comparisons

The 33 cases comprise 10 rod cases, 12 permutations of reaction or
site declarations and 11 rotating-body cases. Each uses the opt-in
`--serial-neighbors` comparison mode. The input matrix, observable
and counter checks are described in the [initial report](../a25ef3f7b344/README.md).

| Evidence | What is compared |
|---|---|
| [Imports](imports.tsv) | Each C++ checkpoint and its GSL file from updates 1 through 10 against uninterrupted stock output. Native restore must preserve the final snapshot bytes. A serial round trip must preserve final XYZ, RNG and the four tables. Update 10 checks the saved state itself. |
| [Standard C++ restarts](paired.tsv) | The original executable reads original, converted and independently generated pairs. All three trajectories, streams, final frames and tables must agree. `uninterrupted_rng` compares stock reload to stock continuous execution separately. |
| [Early C++ restarts](slow.tsv) | Three more starting points with the complete integration time allowance. Each row compares one Rust source with the original source using the stock reader. |
| [Short controls](prefix.tsv) and [raw differences](rounding.tsv) | Two additional runs end at update 8. For each known last-digit difference the script checks the row, axis, printed rounding and full precision serial values within 5e-9 nm. |
| [Execution modes](parallel.tsv) | Each case imports step 1, saves at step 8 and resumes to step 10 in serial, Rayon with one and four threads, four MPI ranks and two ranks with two threads each. MPI and hybrid use `--local-contacts`. Both output trees are compared with serial, including returning from hybrid to serial. Each final snapshot must also match unsplit execution. |

## PBS evidence

| Job | Purpose |
|---|---|
| 311340, 311633, 311635, 312003, 312044, 312048 | Original executable, rod, capture, reordered rod and rotating-body references |
| 314879 | Original failure on the independently generated `planar` step-1 file |
| 314882, 314883, 314885 | Exploratory geometry diagnostics with a fixed encounter probability. Excluded from acceptance results |
| 314886, 314887 | Release suite with ignored tests included and offline serial build from an empty Cargo home |
| 314888, 314889, 314892 | Rayon, hybrid and MPI suites |
| 314890, 314891, 314894 | Existing single-rule surface, single-type assembly and multi-type assembly checks |
| 314893 | Original strict comparison exposed the last-digit `planar` 2 difference. Its dependents 314896 and 314897 did not run. |
| 314901, 314895 | Main and reordered matrices |
| 314900 | Slow stock reloads of `soluble` steps 1 and 2 and `planar` step 1 without shortening the run |
| 314902, 314898 | Changes of execution mode for all 33 cases |

The slow job used the three successful input sets from 314893.
The local verifier compares all nine text and binary pairs against
314901, which repeated the full matrix with the same solver.

The diagnostic build initially inherited a symbolic link from the
old reference tree. Temporary changes to three C++ source files were
reversed and the diagnostic copy was isolated. All files in `src`,
`include` and `EXEs` were checked against `8159fc9`. The original
executable was never rebuilt during this experiment.

The reference executable SHA-256 is
`293ab45e813a8a521d83504d3f84af5e3a35c7285d66ea276ab95246a58a017b`.
The [Rust source hashes](core.sha256) identify the core used by the
acceptance jobs. Use `bash rust/reports/4e1605fdfe04/verify.sh` for
the archived tables. Add `--local` to verify retained jobs and compare
the original reader's trajectories and streams across both revisions.

These short runs do not guarantee long-run trajectory equivalence or
validate indirect surface networks. Keep `restart.rsdat` for exact
continuation within Rust and preserve the neighbor setting.
