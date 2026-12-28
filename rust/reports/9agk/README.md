# GROOVE Rust 0.3.0 packages

[Build 666a5f32](https://github.com/LifeWorks/GROOVE/commit/666a5f326b9992c4dff231b829eb34122cac1f21) uses the same solver source as the [functional checks](../9agi/README.md) and [single-core comparison](../9agj/README.md) at `2d0def16`. Updating the local crate versions changed the installed binary digest. The unpacked package therefore ran the three original models again to check the actual release outputs. All 42 files matched. The [release notes](../../releases/v0.3.0.md) identify the build by the first twelve characters of its commit. The release tag adds the records and documentation.

| PBS | Test | Result |
|---|---|---|
| [377070](377070.log.txt) | Offline install from a clean export | Rust 1.100.0. Formatting, Clippy, documentation and [1,075 tests](377070.tests.log.txt) passed. The 63 ignored cases match the [extended inventory](../9agi/377051.results.tsv) run on the frozen solver. Continuation from step 17 matched the uninterrupted step 39 checkpoint and [joined counts](377070.counts.csv). |
| [377071](377071.log.txt) | Serial package | The 1.4 example resumed from step 4 to step 10. Three separate model runs matched the [original output digests](../9adr/376254.agreement.tsv). See [planar](377071.planar.sha256), [sphere](377071.sphere.sha256) and [catalyst](377071.catalyst.sha256). |
| [377072](377072.log.txt) | Open MPI 4.1.8 package | Two ranks reproduced continuation, contact, assembly, population and surface results. The rank tables, counts and merged coordinates passed. The packaged serial program and data tool match the offline installation in both binary archives. |
| [377073](377073.log.txt) | Parallel source bundle | An empty Cargo home and bundled dependencies produced serial, Rayon, MPI and hybrid programs. All four output directories matched. |
| [377074](377074.log.txt) | Optional rsmpi adapter | One and four ranks passed the Open MPI contracts. Both four-rank adapters matched serial. The [40 collective records](377074.collectives.tsv) come from eight rank logs. The adapter builds from the full checkout. |

[GitHub release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.0) · [SHA256SUMS](SHA256SUMS) · [requests](queue.tsv) · [five-queue comparisons](scheduling/decisions.tsv) · [selected hosts](scheduling/hosts.tsv) · [allocations](scheduling/allocations.tsv) · [receipts](receipts.tsv) · [log hashes](logs.sha256). Job logs omit trailing whitespace. [Upstream branch heads](upstream-refs.txt) for master, optimized 1.3 and optimized 1.4 were read on 28 December 2026 UTC.

## Verify

Run from the repository root. The first command uses only committed records. The second verifies all three downloads, their internal manifests, binaries, workspace versions and embedded build revisions.

```bash
python3 -B rust/reports/9agk/check.py
mkdir -p target
out=$(mktemp -d target/groove-030.XXXXXX)
gh release download v0.3.0 --repo LifeWorks/GROOVE --dir "$out"
python3 -B rust/reports/9agk/check.py --archives "$out"
```

On Kodiak replace `"$out"` in the final command with `target/post-rewrite/666a5f326b99` to check the original staging directory. For a rebuild use the [recorded variables](queue.tsv) and [live queue selection](../../TESTING.md#queue-selection). The serial package job uses `REPLAY_REPORT=9agj/377057` to obtain the nine inputs from `target/pbs/377057.bcm11/cases/{planar,sphere,catalyst}_rust_0/`. If those directories have expired, recreate the inputs with the [original driver](../../tools/upstream_cases/cpu_review.py) and retain the [recorded hashes](../9agj/377057.input-hashes.tsv). The other package jobs have no dependency on this replay. Keep any new results separate.
