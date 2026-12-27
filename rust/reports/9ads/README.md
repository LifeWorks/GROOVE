# 0.2.0 first build and distribution check

Keep these records for **ecbd357ad6b61b1ac404e331ff8ba61d06447f10**. The [compatibility run](../9adt/README.md) found #633 and #634. This build was superseded. Use the replacement revision in the [status](../../UPSTREAM_STATUS.md) for distribution.

| Job | Evidence |
|---|---|
| [376256](376256.log.txt) | [1,045 passed, 63 ignored](tests.log.txt), clean installation, docs, lint and identical native restarts at step 39. The [joined counts](counts.csv) preserve step 17. |
| [376258](376258.log.txt) | Standalone CPU binary archive tested after extraction. |
| [376259](376259.log.txt) | Open MPI binary archive tested with two ranks and a split simulation. |
| [376260](376260.log.txt) | Parallel source package rebuilt offline from the vendored crates. Serial, Rayon, MPI and hybrid outputs matched. |
| [376261](376261.log.txt) | Optional rsmpi adapter using Open MPI passed the one- and four-rank contracts. Both four-rank outputs matched serial. [Digests](rsmpi.binaries.sha256). |

[Archive identities](SHA256SUMS) · [submissions](queue.tsv) · [accounting](receipts.tsv) · [queue choices](scheduling/decisions.tsv) · [logs](logs.sha256). Use the exact driver at this revision and choose an available queue before reproduction. No tag, release publication or default-branch change was made.
