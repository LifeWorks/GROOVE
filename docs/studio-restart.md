# Continue a native run or replay an experiment

[Run settings](studio-simulation.md) · [Results](studio-results.md) · [Worked example](studio-tutorial.md)

Choose **Continue…** to advance from saved state. Choose **Replay…** to
start from the original seed again. These answer different scientific
questions. Replaying is useful for reproducing an experiment. It is
not an independent replicate.

## Continue from a checkpoint

1. Select the completed replica on **Simulation**, or open its numbered
   run folder and choose **Results → Run details**. Look at the original
   program, input and run record. Keep `groove.input`, `run.json`,
   the staged model and templates, and `DATA/restart.rsdat` together.
2. Choose **Continue…** or Alt+K. Verify the displayed checkpoint path,
   model and inherited profile. Use an unused segment name such as
   `part-001`. Enter an **absolute** final step later than the saved
   step, up to `nItr − 1`.
3. Choose **Preview**. Check the restored step and requested endpoint.
   Choose **Start**. The new process restores the saved random stream
   with the checkpoint. It receives no fresh seed or coordinates.
4. Select the new segment in **Results** and choose **Join segments**
   or Alt+M. Studio follows the recorded parents, verifies the staged
   checkpoints and writes a separate `joined-001` directory with a
   `studio-history.json` record. The original parts remain available.
   To continue again, select the most recent actual segment.

![Continuation from step 2 to 6](../rust/reports/studio07/screenshots/restart.png)

The join handles compatible copy numbers, observables and histogram
files. A complete matching boundary is included once. Repeated printed
times elsewhere are retained. A gap, inconsistent lineage or mismatched
boundary requires investigation. Do not sort, interpolate or concatenate
the files to force a join. The joined directory is for analysis.

## Reproduce a fresh start

Select the original fresh run and **Replay…** or Alt+Y. Check the staged
input, initial coordinates, saved seed, endpoint and solver version.
Preview the proposed new output and launch. Keep the two run directories
separate for comparison.

An older GROOVE 0.6.0 local batch can be continued the same way.
For a standalone checkpoint without the batch metadata, or for a
historical C++ `restart.dat` and its associated inputs, use the
[CLI restart guide](reproducibility.md). Renaming an old restart does
not convert its format. A partially written checkpoint may be unusable.
