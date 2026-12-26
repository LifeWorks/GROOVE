# Driver corrections for the final MPI slab and GUI exchange observations

The [attempt receipts](../9va/attempts/receipts.tsv) and the [accepted jobs](../9va/receipts.tsv) use the same production solver `7a1c86ea`. The [driver exceptions](../9va/driver_corrections.tsv) are narrow and preserved with their original failures. Reproduce the small extracts with `python3 -B rust/reports/9abr/collect.py` on the PBS archive. The script reads existing records only.

## MPI fixture staging

[#568](https://github.com/LifeWorks/GROOVE/issues/568) stopped [374184](../9va/attempts/374184.log.txt) before the selected tests could execute. The integration target includes two more fixture files at compile time. Driver `fdf66c6e` stages the tracked fixtures for every user of this one wrapper. The paired, diffusion, pair-only, rigid and rigid pair-only jobs [374213](374213.txt), [374214](374214.txt), [374215](374215.txt), [374216](374216.txt) and [374217](374217.txt) each passed the nine selected tests. Every one of the 36 slab tables matches its [frozen hash](../9ta/comparison.tsv). The complete [hash comparison](tables.tsv) also includes the three GUI tables.

## GUI clock round trip

[#569](https://github.com/LifeWorks/GROOVE/issues/569) stopped [374168](../9va/attempts/374168.log.txt) at the first step-4 return. Observer `0ee0efe2` checks the split and final times in both C++ headers and independently requires the correct native writer, inner layout and step. The [17 clock records](clocks.tsv) all carry a v53 origin of `1.0000000000000002e-6` seconds after the C++ computation in two segments of four and six steps. Computing ten steps directly gives `1e-6`. The observer preserves the native byte comparison and checks the inner data using the original rules.

Of 221 exchange rows, only `release / 4 / back` changes between [360294](360294.tsv) and [374212](374212.tsv). The native file changes from `same` to `diff` and its explanation from `exact` to `time-origin`. Compare the [direct state](release-direct.txt) from line two with the [returned state](release-back.txt) from line three. Those bytes are identical. The other 16 step-4 returns preserve the previously measured coordinate differences. All 30 independent cases and 132 identity records are byte-identical to the previous run. Keep the changed exchange table visible in the final review.
