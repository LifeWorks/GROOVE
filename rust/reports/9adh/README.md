# MPI checkpoint streams and rank ownership

PBS 376214 used the original two-rank 1.4 build from [376071](../9acl/README.md) and Rust `d659dc04`. All five invocations and Clippy passed. The input was the small existing reversible pair with explicit centers, a six-step checkpoint and `rngwrite = true`. The original MPI writer gathers a single model. The [checkpoint writer](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/src/io_mpi/write_gathered_restart.cpp) also writes a serial RNG companion and one per rank.

| Check | Outcome |
|---|---|
| Original RESTARTS and DATA directories | Unqualified state files equal rank 0 byte for byte. Rank 1 has the same length and different contents in both locations. |
| Original restart from step 6 | The only companions available were the two tagged streams. Both ranks reported loading their own file. |
| Rust serial from step 6 | `-r restart6.json` found the unqualified companion next to the archive. |
| Rust deterministic MPI | Two ranks used the explicitly named original `rng_state6_0_np2`, stopped at 8 and resumed through 10 from the native snapshot using `--cpp-model`. |
| Final comparison | Rust serial and MPI matched byte for byte on the native archive, final coordinates and GSL state. See the [three digests](376214.log.txt). |

The deterministic protocol uses one ordered stream. It never interleaves external rank streams. An external restart transfers a global state at the chosen step. For the upstream per-rank stream layout, retain all original companions and use the corresponding upstream executable. The Rust sharded solver instead derives draws from seed, absolute step, identity and channel. Its own archives retain history across migration and different layouts.

## Source review

* `src/cli.rs` resolves the archive and companion. `src/distributed.rs` uses `motion_owners` and `merge_motion` for whole-component decisions. A particle crossing arbitrary slabs retains one owner. The deterministic writer operates on the committed frame. Issue #623 added [rank files](../9adg/README.md) with a single history owner. [376110](../9acq/README.md) covers gathered bonded JSON for points and assemblies. [376138](../9acu/README.md) includes the original gathered archive without an RNG companion.
* `src/distributed/space.rs` assigns spatial owners. `space/dynamics.rs` and `space/assemblies.rs` exchange decisions and update history at the owner. Existing [P7–P11](../9aca/README.md) cover 42 transport rounds on 1–4 ranks (373579), 93 rank frames including 29 empty frames on up to 16 ranks (373366), and 528 frames of competing events, migration, ownership and reciprocal partners (373604). The latter include twelve multi-rank trajectories. 374118 and 374132 cover turnover and recovery. Deterministic and sharded evidence stays separate.
* The original rank limit, two-phase exchange order and per-rank timing implementation depend on its x-column layout. Rust's supported modes and model restrictions are in the [MPI guide](../../mpi/README.md). The tests establish the transfer and ownership behavior listed here. They do not assert matching trajectories between independent algorithms.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=d659dc04c02c44e494ac9e30e4e2928df4c2e6b5,CASE=gathered,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adh && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376214.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/gathered.py) writes individual commands, outputs and diagnostics under each job directory.
