# Shared conversion and bond labels

[347154](before/347154.log.txt) at `a0ccfb2b` reproduced
[#342](https://github.com/LifeWorks/GROOVE/issues/342). On the
single-catalyst switch input, the last adapter reaction also declares
the conversion label. Registering that later bond reset the contribution
from the converted plane point during serial output.

At `7a43552e`, binding declarations create a label entry only if it is
absent. Live bonds are added after conversions. [347157](347157.log.txt)
passed ten checks including the earlier multi-index fixture, single
and multiple catalyst conversions and a bound adapter with the shared
label. Compare the [first receipt](before/receipts.tsv) and [rerun](receipts.tsv).
