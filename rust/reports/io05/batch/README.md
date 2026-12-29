# Independent runs and checkpoints

[Batch receipts](receipts.tsv) · [PBS segment receipts](../segments/receipts.tsv) · [Original reproduction](../audit/378339.log.txt) · [Rust tests](../../../tests/workflow.rs) · [Python tests](../../../python/tests/pybatch.py)

## #654 independent streams

[378339](../audit/378339.log.txt) reproduced identical default streams when the external
launcher omitted the seed on separate indices. [378361](378361.log.txt)
at `88eea5bb` checked the GROOVE batch API, including duplicate indices,
explicit and effective seed collisions, reordered indices, independent
direct controls, error reporting and reuse of the saved inputs across two
continuations. [378363](378363.log.txt) passed all 12 Rust tests including
the historical correction.

[378364](378364.log.txt) at `42371d8d` installed a local wheel and the
original published serial archive from PBS 377788, with its original
manifest, in a new prefix. It checked file, directory and PATH resolution,
legacy name opt-in and missing or non-executable files. [Recorded commands](python.json)
show the two parallel replicas, explicit replay under new indices, two
continuations after removing the original input, a historical continuation
and two deliberately rejected jobs. A request past the last step must fail
and preserve both [log 8](failed-8.txt) and [log 9](failed-9.txt).
Each run inherits the process environment. Records list override keys and
omit their values. Store reproducibility settings that affect scientific
results in the study inputs.

## #658 historical companion

[378362](378362.log.txt) reproduced the initial staging error before the
fix. The diagnostic job succeeded by identifying the expected mismatch.
Using the paired `flat_free/states-5` data with the compiled executable
from 378361, a direct historical restart finished at step 10 with digest
`a1689e23…` and the initial batch command produced `2291022e…`.
[378363](378363.log.txt) at `a5dc1824` verifies the exact final bytes in
both the paired and the intentionally unpaired cases. The [installed
Python result](378364.log.txt) also reports `a1689e23…`. A missing companion
still causes a new stream under GROOVE's original command semantics.
The receipt explicitly distinguishes this case. Pairing is the user's
responsibility since the old random state file carries no iteration number.

## Scheduler lifecycle

The [PBS example](../../../../docs/examples/batch.pbs) at `11588da9` ran
two real jobs on n048 with the development binary from 378363. It still
reported 0.4.1 before the candidate version update. The unmodified release
used for the controls and the development build are identified separately
by their revisions.

| Stage | Job | Options | Saved status |
|---|---|---|---|
| Start | [378365](../segments/378365.log.txt) | replay model and coordinates, steps 0–2, explicit indices 1,2 and two local slots | [Two records](../segments/378365.status.json) |
| Resume | [378366](../segments/378366.log.txt) | prior replica directory, `SEGMENT=continued`, through step 4, no seed option | [All four records](../segments/378366.status.json) |

[Both final checkpoint digests](../segments/final.sha256) match their
respective direct controls in 378364. The seeds have different final states
even though their three data tables coincide. No stochastic tolerance was
used. The job directory under `target/pbs` retains the inputs, outputs,
working copies, failures and complete logs. Prefixes in public receipts
identify the checkout or the PBS root.

For a fresh test use `STAGE=batch` and `STAGE=pybatch` with
[io05.pbs](../../../pbs/io05.pbs). Set `GROOVE_TEST_SERIAL` to the serial
archive beside its manifest. The two scheduler invocations are independent.
The program never submits a job implicitly.
