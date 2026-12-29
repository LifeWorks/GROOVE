# Two-job replica continuation

[Replica controls](../batch/README.md) · [PBS template](../../../../docs/examples/batch.pbs)
· [Queue receipts](receipts.tsv) · [Arguments and commits](../delivery/jobs.tsv)

1. [378365](378365.log.txt) started indices 1 and 2 with their recorded
   streams and stopped at iteration 2. [The first status query](378365.status.json)
   contains the two completed attempts.
2. [378366](378366.log.txt) resumed each checkpoint to iteration 4 in
   its own `continued` directory. [The second query](378366.status.json)
   retains both attempts per replica. Neither command supplies a new seed.
3. [All four hashes](final.sha256) pair the resumed checkpoints with the
   uninterrupted controls from [378364](../batch/378364.log.txt). The two
   streams finish in distinct states even though their short count tables
   agree.

The log shows the then-current development version string 0.4.1.
[The installed 0.5.0 batch checks](../delivery/readback/pybatch.log.txt)
cover the final build. The [installed study](../delivery/378447.log.txt)
checks deterministic continuation across the supported parallel runners.
