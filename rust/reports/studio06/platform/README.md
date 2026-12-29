# Native wheel pilot

[PBS 378517](receipts.tsv) at [b7f4f05b](jobs.tsv) reused the local development
wheel from [378516](../profiles/). [Results](378517.log.txt) cover five
successful independent offline installations on x86-64 Linux. [The probe](../../../python/tests/wheel_smoke.py)
checks architecture, metadata, license, wheel tags, model and count files,
errors and notebook structure. Jupyter execution has its own [evidence](../migration/).

The first [hosted run](https://github.com/LifeWorks/GROOVE/actions/runs/52575373911)
at 43c756b0 produced the [Linux ARM wheel](linux-arm64/build.json).
[3.12](linux-arm64/python-3.12.16.json) and
[3.15](linux-arm64/python-3.15.3.json) tested one [digest](linux-arm64/SHA256SUMS.txt).
The [Windows results](../windows/) retain failure #681 and a qualified retry.
Pilot artifacts are separate from final candidates.
