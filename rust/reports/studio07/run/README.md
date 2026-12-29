# Workbench run evidence

[Full event trace](interaction.log.txt) · [PBS 378742](../jobs/378742.log.txt) · [commit f2e61cfd](https://github.com/LifeWorks/GROOVE/commit/f2e61cfde4d851d71ef762215c71c6c6acce00a9)

This is the development build prior to the manifest version change. The
native window ran under Xvfb and software OpenGL. Only the validation
process used Python. Studio had an empty search path and located the
matching serial solver alongside its executable.

| Action | Record |
|---|---|
| Open via the [file browser](open-model.png) and edit an input under `Experiment β` | [Original](original.inp.txt) and [checked copy](example-model-edited.inp.txt), exact except nItr 5 → 7 |
| [Preview](preview.png), then start twice | One [fresh run](example-runs-001-1-run.json.txt) with 123 through step 2, [completion and log](completed.png) |
| [Continue from the checkpoint](restart.png) | [Saved stream](example-runs-001-1-part-001-run.json.txt), no seed argument, final checkpoint identical to the uninterrupted serial result at step 6 |
| [Join in the GUI](joined.png) | [Seven count samples](joined-copy_numbers_time.dat.txt), [observable](joined-observables_time.dat.txt) and [histogram](joined-histogram_complexes_time.dat.gz) identical to the CLI |
| [Reject the same stream](duplicate.png), then [launch two workers](replicas.png) | [Run records](example-run-records-1.csv.txt) for 123 and 124. Each checkpoint, transition, count, observable and histogram file matches its direct CLI counterpart. [Replay](example-runs-003-1-run.json.txt) matches 123 |
| Automatic seeds | [First](example-runs-004-1-run.json.txt) and [second](example-runs-004-2-run.json.txt) have distinct recorded effective streams |
| [Preflight conflict](conflict.png) and [child failure](failed.png) | [Failed status](example-runs-005-1-run.json.txt) and [diagnostic](example-runs-005-1-output.log.txt) |
| [Run](running.png), [request close](close-running.png), return and stop | [Cancelled](cancelled.png), [retained record](long-runs-001-1-run.json.txt) and [subsequent completion](long-runs-002-1-run.json.txt) |

## Earlier observations retained

* [378732](../jobs/378732.log.txt) opened the [wrong directory](failure-378732.png) after a browser refresh. #689 fixed the path focus in 18081570.
* [378733](../jobs/378733.log.txt) revealed [Alt key echoes](failure-378733.png) in the coordinates and step fields. #690 fixed matching shortcut text in bc45747a.
* [378734](../jobs/378734.log.txt) hit the [staged file conflict](failure-378734.png) before testing the intended child failure. #691 in 51c384f9 retains both scenarios.
* [378738](scheduler-378738.txt) never entered the script on n097. The scheduler held this job after repeated launch failure. It was removed after replacement. [378741](../jobs/378741.log.txt) exercised the core and Python tests on gpu015.
* [378740](../jobs/378740.log.txt) passed the interactive actions, then attempted to read a nested DATA folder under an explicit CLI output. #692 corrected the oracle location in ccdf72ba. All comparisons ran to completion in 378742.

PBS working trees retain the untouched receipts, failure images, inputs,
reference directories and logs in `target/pbs/<job>.bcm11/`. The public
index includes the scheduler summary and paths for the successful run.
