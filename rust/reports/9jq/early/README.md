# First completed original returns

[343777](343777.log.txt) at `e604c9df` captured [three cases](returns.tsv)
from 336508 before reading the [259-row snapshot](integrals.tsv).
All pass on the eight species and time records per case, the seven
generator states and the final coordinate file. The two history cases
use seeds 123 and 2. The release case uses seed 2. Their 302 calls
include six on the previously completed k = 2,500,000 grid and
296 on k = 250,000. The [stored C++ outputs](completed.zip) include
the intermediate frames. The [9jo target](../../9jo/README.md) for
the original returns contains only the final XYZ.

[343807](review/343807.log.txt) rechecked all three tables and
the two ZIP files from Git at `01c17d7f`. Its output matches the first
job byte for byte. This sample is part of the running 16-case series.
Retain the original [#222](https://github.com/LifeWorks/GROOVE/issues/222)
outcomes separately.

```bash
qsub -q "$QUEUE" -v REVISION=01c17d7f7f4a2fe98f083c691e2090944c053f0e,ROW_ARCHIVE=early rust/pbs/plane_finished.pbs
```
