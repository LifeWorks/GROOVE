# Upstream exchange reference corpus

PBS 376111 used the [eleven official model, length and seed tuples](probes.tsv)
from the pinned [1.4 restart format regression](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/benchmarks/nerdss_optimized/regression/restart_format/cases.tsv).
Reference revision `64827a11`, driver `fa1cdfca`, serial binary and
converter from PBS 376070.

Each upstream simulation wrote a JSON archive. The upstream converter
reread that file and emitted canonical JSON plus positional text. Another
pass reread the positional text and wrote both representations again.
The first JSON round trip and the positional round trip were byte-identical
for every case. The [33 hashes](archives.sha256) pin the original JSON,
corresponding text and text-derived JSON. Verify in the job directory
with `sha256sum -c "$GROOVE/rust/reports/9acr/archives.sha256"`.
These are reference checks. Rust import, export and cross-solver
continuation require their own results under #582.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=fa1cdfcaf89989e6e67e8faca56f2b9a8d06f2cd,CASE=schema,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9acr && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376111.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/schema.py) writes individual commands, outputs and diagnostics under each job directory.
