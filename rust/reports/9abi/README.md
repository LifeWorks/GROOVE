# First candidate on one core

[373062](373062.log.txt) executed the [registered comparison](protocol.md) on gpu015, AMD EPYC 9655, CPU 0. The three timed launches per engine followed a warmup. Both used one process and the same CPU. See [queue](queue.tsv), [receipts](receipts.tsv), [original sources](pristine.sha256), [prepared files](manifest.sha256), [binaries](binaries.sha256), [hardware, inputs, clock diff, build output, run logs and sample 1 outputs](evidence.zip).

| Model | C++ wall s | Rust wall s | C++ / Rust wall | C++ / Rust loop | Exactly matching counts |
|---|---:|---:|---:|---:|---:|
| Free switches | 0.414300 | 0.163991 | 2.526 | 3.265 | 101/101 |
| Reversible points | 1.315592 | 6.271639 | 0.210 | 0.188 | 21/21 |
| Heterotrimer | 1.716000 | 4.969679 | 0.345 | 0.334 | 2/11 |

The [raw times](timings.tsv) and [ranges](summary.tsv) include ordinary output. No failed launches. All within-engine repeats reproduced the same populations, positions and generator state. The free and point results agree between engines, including the final generator state and printed coordinates. See [agreement](agreement.tsv), [per-species counts](output_rows.tsv) and [independent rigid onset analysis](../9abl/README.md). The latter attributes the first difference to the restricted C++ neighbor list.

[Serial 373058 and Rayon 373059](inventory/receipts.tsv) passed on `ee7c9557`. [Eight of 21 test selections](inventory/selected.tsv) grew since 9ua. The candidate was superseded before any of the 594 main producers were submitted. #564 and #565 track the high point and rigid costs for these two production workloads. Keep these measurements as the original observation. The final solver must repeat exactly the [registered comparison](protocol.md).
