# First candidate CPU comparison

> **Timing correction for [#635](https://github.com/LifeWorks/GROOVE/issues/635).** The timer used here could include a polling delay of up to 50 ms. Use [376277](../9adz/README.md) for performance decisions. The original observations and output checks are retained below.

The superseded revision ecbd357a completed one warmup and three measured blocks for each of the eight supported engine and model combinations. The [first candidate](../9adt/README.md) needed two fixes, so these are historical timings. Keep the [summary](376262.summary.tsv), [32 process observations](376262.cpu.tsv), [input and binary identities](376262.input-hashes.tsv) and [hardware](376262.hardware.txt) separate from the replacement build. The [pilot](../9adp/README.md) describes the three inputs. The control verifies repeatability and individual balances for each engine. Time histories can diverge between engines.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=ecbd357ad6b61b1ac404e331ff8ba61d06447f10,CASE=cpu_review,SERIAL=376070,LEGACY=376072,MPI=376071,MEASURE=1 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adu && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376262.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/cpu_review.py) writes individual commands, outputs and diagnostics under each job directory.
