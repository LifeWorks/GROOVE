# GROOVE 0.2.0 distribution candidate

The [v0.2.0 release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.2.0) uses the three archives verified here. See the [final release notes](../../releases/v0.2.0.md). The following record describes the original staging and verification steps.

Accepted on **eccdb633ed0b7a7b124c8da425595e59d02984ee** for the [reviewed 1.4 changes](../9adw/README.md). All five PBS jobs finished with exit 0. The candidate files are staged on Kodiak under `target/post-rewrite/eccdb633ed0b/`. This is a private local staging directory. The release decision, publication and merge are separate. The [older distribution](../9ack/README.md) and first [0.2.0 attempt](../9ads/README.md) have separate records.

| PBS | Deliverable | Acceptance |
|---|---|---|
| [376268](376268.log.txt) | Exported checkout, Rust 1.100.0, offline build | [1,046 passed, 63 ignored](tests.log.txt). Formatting, lint, docs, installation and the feature matrix passed. The native continuation from 17 to 39 matched the uninterrupted file, with [three joined count rows](counts.csv). |
| [376270](376270.log.txt) | `nerdss-rs-eccdb633ed0b-x86_64-unknown-linux-gnu.tar.gz` | Unpacked simulation and analysis programs passed the included native, external, geometry and population examples. |
| [376271](376271.log.txt) | `nerdss-rs-eccdb633ed0b-x86_64-unknown-linux-gnu-mpi.tar.gz` | Open MPI 4.1.8, two ranks, split continuation, planar results, histogram, rank output and merged coordinates passed. |
| [376272](376272.log.txt) | `nerdss-parallel-eccdb633ed0b.tar.gz` | Rebuilt from vendored dependencies in an empty Cargo home. Serial, Rayon, two MPI ranks and hybrid outputs matched. |
| [376273](376273.log.txt) | Optional rsmpi adapter in the full checkout | Open MPI passed one- and four-rank contracts and matched serial with both four-rank adapters. See [binary hashes](rsmpi.binaries.sha256). The earlier [MPICH study](../9aci/README.md) uses its own revision. |

[Checksums](SHA256SUMS) · [requests](queue.tsv) · [queue samples](scheduling/decisions.tsv) · [hosts](scheduling/hosts.tsv) · [receipts](receipts.tsv) · [normalized logs](logs.sha256). The source bundle includes the four standard CPU workspaces. The optional adapter needs the full checkout.

The [original proposal](release.md) describes the staged files and the opt-in example at acceptance.

## Check or recover

From the repository root the first command checks the evidence without the binaries. The second checks the three original archives, embedded build revisions and versions, tool lists and the serial executable digest against the [tested build](../9adw/376267.binaries.sha256). Each PBS package job also verifies its own internal file manifest.

```bash
python3 -B rust/reports/9adx/check.py
python3 -B rust/reports/9adx/check.py --archives target/post-rewrite/eccdb633ed0b
```

To recover the original bytes from retained PBS directories into a fresh directory on Kodiak use

```bash
out=$(mktemp -d target/recover-0.2.0.XXXXXX)
cp rust/reports/9adx/SHA256SUMS "$out/"
for job in 376270 376271 376272; do
    cp "target/pbs/$job.bcm11/"*eccdb633ed0b*.tar.gz "$out/"
done
python3 -B rust/reports/9adx/check.py --archives "$out"
```

If those directories have expired, use a checkout of the candidate and the corresponding script and variables in [queue.tsv](queue.tsv). Choose the queue from a fresh [resource check](../../TESTING.md#queue-selection). Create `target/pbs-logs` first and use `qsub -o target/pbs-logs/ -q "$QUEUE" -v "$VARIABLES" "$SCRIPT"` for each build. The optional MPI adapter also needs its [local prerequisites](../../rsmpi/README.md). Record new hashes if the compiler, dependency set or platform differs.
