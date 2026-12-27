# NERDSS 1.4 upstream inventory and reference builds

GROOVE starts at [375b942d](https://github.com/LifeWorks/GROOVE/commit/375b942d89066283fe59853596978ea3d5f8d55f).
The earlier acceptance used [8159fc90](https://github.com/JohnsonBiophysicsLab/NERDSS/commit/8159fc90acb159941f596a2b47c04492925f24e6).
Keep that comparison and the local legacy tag separate from this new study.

| Pinned upstream history | Newly reachable commits |
|---|---:|
| [Original to the 1.3 reference](https://github.com/JohnsonBiophysicsLab/NERDSS/compare/8159fc90acb159941f596a2b47c04492925f24e6...bf0eccd433ae5d41d0487558a9dba50c69e00946) | 294 |
| [1.3 reference to the audited 1.4 tip](https://github.com/JohnsonBiophysicsLab/NERDSS/compare/bf0eccd433ae5d41d0487558a9dba50c69e00946...64827a11f86a2fa13a4e40499dbbb7d33f4d6f41) | 121 |

The [local history index](commits.tsv) contains 415 distinct commits. The
combined range has the same set. It includes 75 pull request merges and
109 other integration points. Of the 75 PRs, 73 appear directly along
the first-parent line. The remaining two are nested. A single integration
can affect multiple rows of the [functional review](../../UPSTREAM_TRACKING.tsv).
The two trees differ at 1,209 paths, including 284 under EXEs, include and
src. This count includes C++ reorganization. It does not measure the
amount of Rust work. See [the audit method](../../UPSTREAM.md).

| PBS | Mode | Queue and node | Result |
|---|---|---|---|
| [376070](376070.log.txt) | Serial and the official JSON and positional converter | capybara, n049 | Exit 0 |
| [376071](376071.log.txt) | MPI | craven, n045 | Exit 0 |
| [376072](376072.log.txt) | Serial legacy stream | maggard, n100 | Exit 0 |

All three [jobs](queue.tsv) extracted identical sets of 272 files from
`64827a11f86a2fa13a4e40499dbbb7d33f4d6f41`. The [driver](../../pbs/upstream_reference.pbs) used GCC 11.5,
GSL 2.6, Open MPI 4.1.8 and `-O3 -ffp-contract=off`. Their logs retain
the input manifest digest and each binary digest. No reference binaries
or copied engine code are tracked. See [queue choices](scheduling/decisions.tsv),
[hosts](scheduling/hosts.tsv) and [receipts](receipts.tsv). Building the
reference does not establish feature equivalence.

To reproduce from a full clone after [fetching the upstream history](../../UPSTREAM.md),
choose an eligible queue for each build. Set MODE to serial, mpi or legacy.

```bash
mkdir -p target/pbs-logs
rev=b2a72fb26baa6f79400a438d7581ccee2e7357fa
up=64827a11f86a2fa13a4e40499dbbb7d33f4d6f41
qsub -o target/pbs-logs/ -q "${QUEUE:?}" -v REVISION="$rev",UPSTREAM="$up",MODE="${MODE:?}" rust/pbs/upstream_reference.pbs
```

For a historical reproduction use the driver at the recorded revision.
Look for `target/pbs/<job>.bcm11/peer/bin/` and `binaries.sha256`.
Compare the SHA of the upstream source before reusing an existing build.
