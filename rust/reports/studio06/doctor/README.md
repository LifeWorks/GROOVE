# Read-only component diagnosis

[Original inputs](jobs.tsv) · [PBS receipts](receipts.tsv) · [Probe](../../../src/workflow/doctor.rs) · [Checks](../../../python/tests/studio_doctor.py)

PBS [378573](378573.log.txt) at 1887e5ca passed its initial assertions.
Review of [the default output](378573-base.json) showed the PBS wrapper
version under the MPI field. This is [#682](https://github.com/LifeWorks/GROOVE/issues/682).
The executable path was correct.

PBS [378574](378574.log.txt) at 93391f0b on the same node checked the fix.
The [wrapper](378574-pbs.json) remains visible without a spurious MPI
version. [Open MPI 4](378574-4.json) and [Open MPI 5](378574-5.json)
report 4.1.8 and 5.0.8. [Serial only](378574-absent.json), [base](378574-base.json),
[desktop](378574-desktop.json) and [full](378574-full.json) retain
distinct interpreter and metadata inventories. No test-directory files
appeared during diagnosis. Both native alias paths worked without Python.
Three command tests and twelve workflow tests also passed.

Paths in the records below use placeholders for the two checkouts.
The probe reports distribution metadata, command paths and launcher
banners. It does not claim a graphical session or a working multi-node
runtime from metadata alone.
