# Optional serial parameters and effective random streams

The [driver](../../pbs/initial_stream.py) takes its model and optional
working-directory stream from [370629](../9aaq/README.md). All captures
use the same input, placement seed and solver 316507 for C++. The
[reference capture](371091.log.txt) at `18bda2f6` recorded three input
rejections. See [before.tsv](before.tsv) and [original files](stock.zip).

[371111](371111.log.txt) on `bae7f27e` passed all three comparisons and
strict library and executable Clippy checks. [streams.tsv](streams.tsv)
and [output](fixed.zip) show identical initial coordinates for all six
solver runs. With `fromRestart=true` and no file, motion follows the
seeded stream. With a working-directory `rng_state` it follows the saved
stream after placement. The final positions and GSL states match C++ in
each case. All 30 numbered streams match. A continuation from serial
step 6 still ends identically with a different working-directory stream.
The third pair records both unknown annotation warnings and retains the
unmodified motion.

[371112](371112.log.txt) passed 40 serial integration tests with one
ignored, retaining rejection of a malformed Boolean, nonreflecting wall,
conflicting geometries and unsupported reaction fields. [371120](371120.log.txt)
passed the rotating-carrier test with its conflicting flag controls.
See [submissions](queue.tsv) and [receipts](receipts.tsv).

## Serial option consumers

* [Parameters](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/classes/class_Parameters.cpp) reads 20 keys.
  The interval, frame, RNG, bond and association writers, physical step,
  deadline, cluster check and both association limits are runtime settings.
  `fromRestart` in the input is read after the command-line choice of a
  new or restored system. A fresh run can read a local stream at the start
  of motion. A true continuation uses the archive and its chosen stream.
  Global name and mass are descriptive. The original parser computes
  type and species totals. Its initial complex count adds supplied copies
  to a nonzero declared total. That offset is reported as a warning in
  Rust and is excluded from the actual inventory.
* [Boundary parsing](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/parser/parse_input.cpp) recognizes 11
  keys. Box sizes, sphere and compartment flags or radii, compartment
  diffusion and density, and the template-confirmed implicit reservoir
  have active consumers. The three wall names describe reflecting walls.
  No periodic propagation path uses these values in the stock solver.
  Unsupported physical boundary requests are rejected explicitly.
* The [written schedule](../9aau/README.md) and [decision tests](../9aat/README.md)
  include normal and rejected associations. Input compatibility does not
  change the original physical tolerances.
