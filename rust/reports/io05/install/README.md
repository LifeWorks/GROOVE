# Private Python installation check

[PBS 378423](378423.log.txt) used d7bce893 and the verified wheel from
[378422](../extras/README.md) with unchanged extension and Python inputs.
The [exercise](check.sh) uses the [cache builder](../../../pbs/io05_wheels.sh)
and the [installer](../../../python/install.py). See the [receipt](receipts.tsv)
and [full pip inventory](full.txt). The checkout path is abbreviated.

All 91 files matched their original digests. Both base and full
environments used directories containing a space. A second installation
at either existing path failed as required. The first installation
remained usable. The base read the saved table without scientific
dependencies. Full loaded the external object, Qt, kernel and conversion
dependencies and read the same five observations without modifying the
solver. This development check leaves the final artifact readback open.
