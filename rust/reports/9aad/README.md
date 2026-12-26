# Independent surface channels after header reconciliation

PBS [369863](369863.log.txt) at `46bf9650` uses the unchanged simulation code from [369844](../9aac/README.md). The checker requires the actual original and exported prefix labels and first observation. It reads all returned rows including the repeated endpoint and requires identical values on repeats. The original [369756](../9aaa/README.md) remains unchanged.

The [15 paths](surface.tsv) agree over 150 population rows, 147 ordered XYZ frames and 135 subsequent generator states. The two state models also agree for 48 observation timestamps each across the five paths. In [switch](switch.csv) the free U site converts to P. In [plane](plane.csv) it binds the adapter. The other site of the catalyst retains its independent adapter rule. The one-rod control retains its free tip and alternates capture and release.

The remaining R07d review concerns distinct reaction mechanisms. These cases do not establish general equivalence for every implicit lipid state change.
