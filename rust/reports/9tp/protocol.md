# Rank startup on the two-node scaling decks

Pin solver 7bd4f5ba and the driver in queue.tsv. Request two nodes with
four cores apiece per model. Use the 9is rigid and 9if reactive strong
and weak decks, seed 123, 1/2/4 ranks and 1/2 workers per rank. Only
four-rank runs span nodes. Preserve placement, allocation, hardware,
scientific fingerprints, original baseline counters and all repetitions.

For each configuration rotate the order of three modes over three
repeats. Base uses --profile-exchange alone. Observe adds local timers.
Sync adds two empty length exchanges outside step counters, immediately
before opening output and immediately after emitting the initial frame.
The existing per-model acceptance scripts still apply to base. Require
identical merged reader output, rank events, particles, transition
records, checkpoint bytes and non-time traffic and exchange counters
across every repeat and mode for a fixed configuration. Verify the five
MPI family counts on every rank including exactly two additional
allgathers only for sync. No change in random draws or decomposition.

Retain every rank's opening, frame, entry wait, ready wait, first step,
first wait, subsequent 19 steps and full 20 steps in nanoseconds.
For observe and sync also sum the four setup fields and all 20 steps
on the same rank. This partial duration excludes initialization before
the probe, work between timed steps and final writes. Never substitute
it for external wall time. Report the median of three per-launch rank
maxima separately for each metric. Keep the original full scaling
gate, including slow first steps. Treat timings as diagnostic evidence
on this allocation only.
