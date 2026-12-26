# Free point trajectories and returns

[368953](368953.log.txt) passed at [f36e8129](queue.tsv). The [same reader and comparison](../../pbs/point_replay.py) obtained identical counts and ordered live XYZ poses for all 71 [frames](points.tsv). After the initial frame of each run all 64 active MT19937 generator comparisons agree, including the 4,996 bytes used by GSL. This covers a free source and binding, replenishment after binding, and independent sink and source targets (#482, #494, #496 and #497).

Fresh runs use the [original](../9yw/reference.zip) model, coordinates and seed. The first two cases also return directly from original text and RNG at step 1 with input and at step 2 without input. Independent native and paired returns are covered in [9yx](../9yx/README.md). [Frame ordering](../../src/simulation/population.rs) is captured before compaction. The original declared height and actual live count remain separate in the table (#7). Rust prints the live count.
