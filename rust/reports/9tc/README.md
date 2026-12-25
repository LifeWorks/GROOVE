# Two-arrow comparisons with both partners on the plane

PBS 357207, 357210 and 357212 used `3eb95af9` with the unmodified
reference binary from 317103. Each original trajectory completed
within the [declared time](protocol.md). Among the 120 frames from
the original reversible declarations, 39 agreed on all five fields.
Using separate arrows in both engines produced 120/120 exact frames
including the GSL records. The twelve terminal counters sum to 16
forward and two reverse events.

The Rust signed counter equals the difference of the two arrow
counters throughout. These comparisons extend [9sz](../9sz/README.md)
to two lipids. Keep the [original trajectories](../9su/README.md)
and their #130 differences separately.

```sh
python3 -B rust/reports/9tc/verify.py
```
