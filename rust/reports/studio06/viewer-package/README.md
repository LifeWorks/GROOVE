# Independent native package pilot

[Receipt](receipts.tsv) · [Revision](jobs.tsv) · [PBS 378585](378585.log.txt) · [Digests](SHA256SUMS) · [Runtime](runtime.txt) · [Reader and export test](../../../pbs/studio_native.sh)

At 34aafb40 the Linux x86-64 native viewer was rebuilt from the separately
extracted offline source archive with a fresh Cargo home. The package
includes the GPL, dependency sources, Cargo locks and a hidden Cargo
configuration. A smaller binary archive includes the Linux notices for
147 crates and the bundled fonts. The source was 51,990,228 bytes and
the separate program archive 5,455,735 bytes. This pilot is separate
from the fixed-revision delivery.

The extracted program passed display detection, title and column changes,
load and selection actions, export and comparisons of all points in
the [CSV](counts.csv) and [SVG](counts.svg). No Qt, Python or MPI shared
libraries were required. The earlier [example view](../native/view.png)
shows this same frozen input. The new screenshot, original logs and
original notices remain under `target/pbs/378585.bcm11`.
