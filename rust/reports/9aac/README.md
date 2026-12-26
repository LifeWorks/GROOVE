# Surface state changes with independent scaffold channels

The solver at `3a430bad` derives enzyme roles from the templates following the optional six-site body. It checks state and bond endpoints independently of the number of scaffold reactions. The membrane state path is identified by the plane states. The [coupled module](369844.log.txt) passes both the new case and 352 checks with 41 ignored. This includes the original negative tests for ambiguous conversions and omitted catalyst bonds.

[369843](369843.log.txt) verified the first four switch paths but failed after a successful C++ return. The [first observation](prefix.csv) carries the header. Stock [appended rows](observables.csv) start with step two. Reading that first returned data row as another header lost step two. Preserve the initial exit 1, the [partial comparison](surface.tsv) and #511. See [9aad](../9aad/README.md).
