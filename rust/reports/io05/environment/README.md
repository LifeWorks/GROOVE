# Optional stack feasibility

[Receipts](receipts.tsv) · [Python lock](py312.lock) · [Exact downloaded files](SHA256SUMS) · [Cargo probe lock](probe.lock)

- [378345](378345.log.txt) on n048 selected 90 binary wheels for Python
  3.12.8 and glibc 2.34 from [the requested versions](requirements.in).
  A local `--no-index` installation passed `pip check`. The reference
  analysis, system, ODE, Tk and Qt modules imported. This identifies an
  environment for testing, without certifying the GUI or a production wheel.
- [378346](378346.log.txt) on gpu015 downloaded the pinned PyO3 graph, then
  used a clean Cargo home and the local vendor directory to build a small
  abi3 extension. A maturin Linux wheel was installed locally and preserved
  two labels including non-ASCII text. This probe is separate from GROOVE.

For later checks the reference environment and wheelhouse are under
`target/pbs/378345.bcm11/{python,wheels}`. The Rust dependencies and
build interpreter are under `target/pbs/378346.bcm11/{vendor,build}`.
These are private job directories. Use the locks to reconstruct dependencies
on a new installation. The candidate still needs a separate installation
test. No package was registered or uploaded.
