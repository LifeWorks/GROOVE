# Start, monitor and stop a local simulation

[Edit inputs](studio-model-editor.md) · [Continue a run](studio-restart.md) · [Reproducibility](reproducibility.md) · [Tutorial](studio-tutorial.md)

The desktop starts separate local solver processes. Use a workstation
for this workflow. On Kodiak use a [PBS job](kodiak.md) for simulations,
including desktop tests. Never use the login host for a run.

## Configure and review

1. In **Model**, save your edits, check the deck and select **Configure
   run**, or choose **Simulation**. Check that **Input model** points
   to the version you intend to run.
2. Use the bundled `groove` executable. The workbench looks beside its
   own program and on the search path. You can browse to a separately
   installed `groove-rayon` and choose its worker count. Multiply
   workers per process by concurrent jobs when reserving CPU cores.
   Use the [parallel guide](../rust/MPI_TUNING_GUIDE.md) and CLI for MPI.
3. Choose **Coordinates** if you have an initial file. Select an
   **Output** folder with unused numbered destinations. Existing
   replica directories are protected. Use a new batch folder when
   repeating a run.
4. Select **NERDSS 1.4** only when appropriate. Enter an optional
   **Absolute final step**. With `nItr = 7`, the indices are 0 through
   6 inclusive. A blank endpoint runs to 6. A first part ending at
   step 2 can later continue to 6.
5. Set **Replicas** and **Concurrent jobs**. Use one of each for a single
   run. Independent simulations can have the same inputs but must use
   distinct random streams. Use the seed policy below.
6. Choose **Preview** or F8. Read the interval, step duration, compatibility
   notices, staged commands and seeds. Preview creates no run folders.
   A previewed command assumes the staged working directory. Use the
   **Copy** control for the full text. After changing settings, preview
   again. Keep external files unchanged from preview through launch.
7. Press **Start** or F9. Progress continues when you switch pages.

![Reviewed command and seed](../rust/reports/studio07/screenshots/preview.png)

## Choose and retain random streams

| Policy | What happens |
|---|---|
| Automatic | Each preview generates distinct nonzero seeds. Start uses the displayed list. Save the records for future replay. |
| By index | Replica 1 uses seed 1, replica 2 uses 2, and so on. Repeating an index replays a stream. This matches the default of `groove batch`. |
| First seed | Enter the initial integer. The batch increments it by one per replica. For a single experiment enter the exact seed. |
| Seed list | Enter one integer per replica in order, separated by commas. For two runs, try `123,124`. |

Seeds must be integers between 0 and 4294967295 inclusive. Seeds 0
and 4357 select the same stream. Equivalent streams cannot share an
independent batch. Separate batches can deliberately reuse a stream.
Keep solver version, profile, input snapshot, coordinates, requested
endpoint and seed with every result. **Export run records** writes a
new CSV containing the seeds, status, commands and locations. The
numbered directories retain `run.json` and `output.log`.

The replay example fixes the centers of the molecules. The solver still
samples site orientations. The supplied close centers can lead to
overlapping sites for some seeds. Use the tutorial seeds for that
exercise. For independent runs starting from random positions, leave
**Coordinates** empty. If an experiment requires fixed centers, retain
the rejected run and report the initialization failure. Do not quietly
replace a failed seed or change the initial conditions.

## Watch and stop

Choose a replica to inspect the tail of its combined output and error
log. The step estimate comes from the most recent complete copy-number
sample. It can lag while the solver buffers output. A progress
percentage alone cannot establish completion. Check the terminal status
and log. The [active screen](../rust/reports/studio07/standalone/running.png)
shows a nonzero step early in a large job.

Use **Stop** or F10 to request batch cancellation. Wait for the
cancelled state. When closing an active window, **Cancel** keeps it
running and **Stop and close** waits for the child processes to exit.
Keep failed and cancelled folders for diagnosis. A stopped run may
lack a usable checkpoint. Start **New experiment** with a fresh output
location after correcting an error. Select **View results** on a
completed run to inspect the saved data.
