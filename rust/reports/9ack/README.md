# Rust 0.1.0 candidate at [5ee2b402](https://github.com/LifeWorks/GROOVE/commit/5ee2b402aef00e7e90b4d307259fb24b308985e3)

**Ready for a publication decision.** This is the tested maintenance build.
The earlier [GitHub draft build](../9acf/README.md) targets `1aae781f`.
Keep its assets separate. The newer files are staged locally under
`target/post-rewrite/5ee2b402aef0/`. No public release or new tag was created.

The new revision contains the [shared sample and restart repair](../9acg/README.md),
[CPU changes](../9ach/README.md) and an [optional rsmpi workspace](../9aci/README.md).
The binary packages use the serial workspace or the existing Open MPI 4
runner. The parallel source package includes the serial, Rayon, Open MPI 4
and hybrid workspaces. The rsmpi adapter is available from the full Git
checkout. The independent [CUDA evaluation](../9acj/README.md) was recorded
later. The binaries contain no CUDA runner.

| PBS | Artifact or check | Result |
|---|---|---|
| [375914](375914.log.txt) | `nerdss-rs-5ee2b402aef0-x86_64-unknown-linux-gnu.tar.gz` | Unpacked executable, analysis tools, native and supported legacy restart examples, counts, rotations, assemblies and population changes passed. |
| [375915](375915.log.txt) | `nerdss-rs-5ee2b402aef0-x86_64-unknown-linux-gnu-mpi.tar.gz` | The above plus Open MPI 4.1.8, two-rank continuation, planar output, histogram, merged coordinates and rank files passed. |
| [375916](375916.log.txt) | `nerdss-parallel-5ee2b402aef0.tar.gz` | Rebuilt offline from vendored dependencies in a fresh Cargo home. Serial, Rayon, two-rank MPI and hybrid outputs matched. |
| [375917](375917.log.txt) | Full exported checkout, empty Cargo home, Rust 1.100.0 | [1,020 tests passed, 59 ignored](tests.log.txt), installation and docs passed. Step 39 native checkpoints matched for the continuous and split-at-17 runs. [Joined counts](counts.csv) retained the split. |

[Archive checksums](SHA256SUMS) · [requests](queue.tsv) · [queue selection](scheduling/decisions.tsv)
· [hosts](scheduling/hosts.tsv) · [receipts](receipts.tsv) · [proposed release text](release.md).

## Verify or recover the artifacts

Run from the repository root. The first command uses only committed evidence.
The second also compares all three compressed files, their embedded revisions,
the binary lists and source package metadata. It runs no packaged executables.

```bash
python3 -B rust/reports/9ack/check.py
python3 -B rust/reports/9ack/check.py --archives target/post-rewrite/5ee2b402aef0
```

If the staging directory is unavailable on Kodiak, recover into a fresh
directory from the original PBS results. Keep these original bytes for
comparison. Builds on other machines can have different binary digests.

```bash
out=$(mktemp -d target/verify-5ee2b402.XXXXXX)
cp rust/reports/9ack/SHA256SUMS "$out/"
for job in 375914 375915 375916; do
    cp "target/pbs/$job.bcm11/"*5ee2b402aef0*.tar.gz "$out/"
done
python3 -B rust/reports/9ack/check.py --archives "$out"
```

Use the [installation example](../../../README.md#build-and-run) with
the extracted `bin/` directory or follow the package's `README.txt`.
The MPI archive needs a matching Open MPI 4 installation. The offline
source package includes `REBUILD.md`. For a fresh build, select an eligible
queue by current availability and backlog before each job. Run only missing
checks. The binary builds and offline source build are independent.

```bash
rev=5ee2b402aef00e7e90b4d307259fb24b308985e3
mkdir -p target/pbs-logs
qstat -Q maggard craven capybara kevlishvili zeke
qsub -o target/pbs-logs/ -q "${QUEUE:?}" -v REVISION="$rev",INCLUDE_MPI=0 rust/pbs/package.pbs
qsub -o target/pbs-logs/ -q "${QUEUE:?}" -v REVISION="$rev",INCLUDE_MPI=1 rust/pbs/package.pbs
qsub -o target/pbs-logs/ -q "${QUEUE:?}" -v REVISION="$rev" rust/pbs/thread_package.pbs
qsub -o target/pbs-logs/ -q "${QUEUE:?}" -v REVISION="$rev" rust/pbs/release_check.pbs
```

Before publication, check that the release target, the three archive names,
their embedded revisions, the asset checksums and the release text refer to
one build. The current draft is older. Publishing it unchanged would omit
the later changes.
