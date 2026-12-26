# Counting both sides before and after passage

[368231](368231.log.txt) at [bd4cf3f1](queue.tsv) read both original trajectories in [9yb](../9yb/README.md) and ran both Rust trajectories. The [reader](../../pbs/transfer_balance.py) checks the frame markers, duplicate endpoint, two records per live body, side, type and total. It checks lengths before pairing frames (#487 and #489).

The [22 rows](balance.tsv) include printed heights. For ordinary rates the original overstates the number of records at steps 4 and 9 (#7). The first six population pairs agree. Coordinates and generator state first diverge at step 5. See the [controlled replay](../9yo/README.md) for the effect of visiting reused slots first (#164). Keep the production order and these differences.

For the free target, one copy of each type is initially free. Only A can be created and only B can be removed. Before the next crossings the total must be `max(A,1) + min(B,1)` using the previous frame. Crossing conserves that total. Rust meets the identity at all ten steps and finishes with two A and zero B. The original source-only list stays empty and the count reaches eleven A (#483). The check derives the expected total without using either simulator's target logic.
