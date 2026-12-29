# Installation and regression records

All eight local files have the same [source revision](https://github.com/LifeWorks/GROOVE/tree/9a1c17c726b7d7aeab192ebf62292dd839124ef9).
Start with the [illustrated desktop session](desktop/) or the
[44-workflow record](contracts.tsv). The [job index](../jobs.tsv)
identifies the queue, host, driver and input revision. The unabridged
local job layout is `target/pbs/<number>.bcm11/` in the 0.7 worktree,
with scheduler logs under `target/pbs-logs/`. The Git copies normalize
checkout and home prefixes and log whitespace. Scientific data, input
files, captures and the two desktop checkpoint lists retain the recorded
content. CLI output and logs can include expected failures of negative
controls.

| Job | Verification |
|---|---|
| [378837](../jobs/378837.log.txt) | Native desktop and offline source. Seven unit tests, one real installed project, interaction, seven-point continuation, original viewer keys, ten analysis exports, both shells and an older solver checkpoint. |
| [378838](../jobs/378838.log.txt) · [378844](../jobs/378844.log.txt) | Open MPI 5.0.8 and 4.1.8. Distribution, saved-state change from two ranks to one in both adapter directions, compatibility profile, rank tables and CIF. |
| [378840](../jobs/378840.log.txt) | Linux ABI3 wheel, [five interpreter outcomes](linux-wheel.tsv), locked Python sources, base, full and notebook. The system311 row is CPython 3.11.13. |
| [378841](../jobs/378841.log.txt) · [378843](../jobs/378843.log.txt) | Offline parallel rebuild and serial package, respectively. |
| [378845](../jobs/378845.log.txt) | Source comparison, full default test selection and separate installed run. [Individual tests](serial-checks.tsv) preserve each older result. |
| [378850](../jobs/378850.log.txt) | [Eight inputs](artifacts.tsv), [digests](local-SHA256SUMS) and source identity. This subset excludes hosted wheels. |
| [378853](../jobs/378853.log.txt) | Installed joint test. [Twelve compatibility cases](cases.tsv), [logs](readback/), [cross-client comparison](readback/crosscheck.log.txt), [migrated example](comparison.json), [previous](old-table.csv) and [new table](table.csv). |
| [378854](../jobs/378854.log.txt) | Six study checks plus serial, Rayon, Open MPI 4 and hybrid Open MPI 5 continuations. |
| [378856](guides/bash.txt) · [378857](guides/fish.txt) | Separate literal shell instructions, original submissions and [readback commands](guides/readback.txt). Each sample project has its own `target/pbs` under `target/verify07/docs-{bash,fish}/groove-runs/first-pair/`. |

[378839](launch-378839.txt) and [378842](launch-378842.txt) were held
before scripts started on n050. Scheduler records show exit −3. The
affected Open MPI 4 and release checks first ran on n051 and n100,
respectively. No prior results from an executed check were discarded.

## Interpreting the records

The first seven fields in [contracts.tsv](contracts.tsv) retain the
original identity, weight, classification, requirement, reference
revision and PBS jobs. The Studio dependency column preserves the
0.6.0 mapping. Paths in `changed_listed_files` compare the implementation
references in [that register](../../../STUDIO_DEPENDENCY_MATRIX.tsv)
against the candidate. A dash means that the listed files were unchanged.
New controls and shared modules are covered by the [desktop register](../../../NATIVE_STUDIO_FEATURE_MATRIX.tsv).
All listed evidence paths are relative to this folder. Older references
retain their original date and role, including the already completed
13-notebook inspection, analysis performance controls and upstream
tracking. No historical scientific tolerances have changed.

The [Qt window](readback/window.png), [plot](readback/sum.png),
[playback](readback/playback.png) and [notebook plot](readback/notebook.png)
are from separate installed compatibility clients in 378853.
They do not contribute runtime components to the [Rust installation](desktop/).
