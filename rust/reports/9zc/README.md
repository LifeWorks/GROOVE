# Free births after release

[368916](368916.log.txt) passed the [returning A case](../../tests/turnover.rs) and all 28 enabled turnover tests at [5d1c8b76](queue.tsv), with two ignored. A and R bind on step 1. On step 2 the release counts towards the target and leaves two points. Input-paired continuation matches the direct snapshot. [Free creation](../../src/turnover.rs) now runs after [release](../../src/binding.rs) and before contact selection (#496).

[368915](368915.log.txt) at the same revision exited 1. The two binding inputs match in all 60 [frames](points.tsv) across fresh, paired and standalone runs. All 11 independent pose sets, counts and all ten independent generator comparisons agree. Only the ordered rows at steps 3 and 8 differ. Scheduled XYZ precedes vacancy compaction in the [original](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/EXEs/nerdss.cpp). [9zd](../9zd/README.md) checks #497 without sorting away this difference.
