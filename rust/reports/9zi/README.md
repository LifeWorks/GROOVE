# Serial suite after conditional assembly review

[369077](369077.log.txt) passed the previously stopped [serial job](../9zg/README.md) at [21ff7ab7](queue.tsv). The formatting, PBS log policy, Clippy, warnings-as-errors documentation build and archived source manifest checks passed. The test binaries reported 987 passes and 59 ignored, with no failures. This includes the [assembly fixture correction](../9zh/README.md) for #499 and the new free-source and target cases for W17. It is a serial module check, independent of the final candidate acceptance run.
