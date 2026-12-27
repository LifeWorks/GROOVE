## GROOVE Rust 0.1.0

This candidate uses [5ee2b402](https://github.com/LifeWorks/GROOVE/commit/5ee2b402aef00e7e90b4d307259fb24b308985e3). It provides the
NERDSS simulator, native continuation, readers for supported historical
checkpoints and downstream data tools. The [Rust guide](https://github.com/LifeWorks/GROOVE/blob/5ee2b402aef00e7e90b4d307259fb24b308985e3/rust/README.md)
covers model input, restarts and parallel execution.

### Choose a package

- For Linux x86-64 GNU, the serial archive includes `nerdss-rs` and
  `nerdss-data`. Start with the included examples and `README.txt`.
- The archive ending in `-mpi.tar.gz` also includes `nerdss-rs-mpi`.
  It requires a matching Open MPI 4 runtime.
- The `nerdss-parallel` archive includes vendored crates and instructions for
  offline builds of serial, Rayon, Open MPI 4 and hybrid executables.
  The optional [rsmpi adapter](https://github.com/LifeWorks/GROOVE/blob/5ee2b402aef00e7e90b4d307259fb24b308985e3/rust/rsmpi/README.md)
  is a separate source build in the Git checkout.

Download `SHA256SUMS` and the selected archive into one directory.
To verify and unpack the serial archive, run

```bash
file=nerdss-rs-5ee2b402aef0-x86_64-unknown-linux-gnu.tar.gz
grep -F "  $file" SHA256SUMS | sha256sum --check --strict -
tar -xzf "$file"
cd "${file%.tar.gz}"
sha256sum --check --quiet --strict SHA256SUMS
```

### Validation and limits

The clean build passed 1,020 tests with 59 ignored. Native continuation
from step 17 to 39 matched the continuous checkpoint. Four offline builds
agreed on the packaged parallel example. The [original acceptance report](https://github.com/LifeWorks/GROOVE/blob/5ee2b402aef00e7e90b4d307259fb24b308985e3/rust/FINAL_ACCEPTANCE_REPORT.md)
and [subsequent CPU measurements](https://github.com/LifeWorks/GROOVE/blob/5ee2b402aef00e7e90b4d307259fb24b308985e3/rust/reports/9ach/README.md)
describe the tested scope. The point model was faster than the original
C++ on the comparison host. The rigid trimer took 10.4% longer. Results
depend on the model and hardware.

See the [compatibility guide](https://github.com/LifeWorks/GROOVE/blob/5ee2b402aef00e7e90b4d307259fb24b308985e3/rust/COMPATIBILITY.md) before
importing legacy files. Some historical models need additional inputs or
options. Three old archives lack required metadata ([#459](https://github.com/LifeWorks/GROOVE/issues/459)).
The shared template has been [restored](https://github.com/LifeWorks/GROOVE/blob/5ee2b402aef00e7e90b4d307259fb24b308985e3/rust/reports/9acg/README.md).
The conflicting macro rates in [#530](https://github.com/LifeWorks/GROOVE/issues/530) still require a model
author's decision. Keep original trajectories and their paired generator states.
