# Python wheel boundary

[Probe](../../../python/tests/pyapi.py) · [Frozen names](../audit/exports.tsv)
· [Output](378372.log.txt) · [Receipt](receipts.tsv)
· [Revision](https://github.com/LifeWorks/GROOVE/commit/edce5f4fb81615dd310bb97aa76bee35b1595f0b)

PBS 378372 installed the wheel alone from the archived revision on gpu015.
The empty environment loaded the launcher and extension without the reference,
NumPy, pandas or Matplotlib. Accessing the optional System class named the
missing extra. The development driver then linked the read-only packages
from [378345](../environment/) into this job's environment for compatibility
checks. The distribution gate repeats installation from local wheels.

With process launches disabled, the installed extension and data frame reader
returned the five exact observations 3, 2, 3, 2, 3. A missing path yielded
`ValueError` and an invalid argument type yielded `TypeError`. The test
checked the frozen version guard, all 16 root exports and the ODE, launcher
and visualization re-exports. `Analyzer` and `Simulation` come from GROOVE.
The other 14 preserve the actual optional package objects. This confirms the
import contract. Each scientific and display contract has a separate row
in the [matrix](../../../IONERDSS_FEATURE_MATRIX.tsv).
