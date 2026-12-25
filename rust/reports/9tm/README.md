# Stateful point additions before a second rate file

PBS 358403, 358410 and 358419 ran on `22a1bed5`. All 48 histories
agree through the [eight scheduled segments](protocol.md).
These include 384 rank segments, 1,680 frames and 864 transition
reports. Each starts with the same serial origin read in both formats
and appends three C particles. The new transition table starts at
step one, the old two at zero. The immediate two-rank hybrid
manifest resumes at the same step and preserves the initial counts.

Using a shared name leaves all positions, populations and clocks
unchanged. For a return declared first its starting count of three
contributes once. A contact declared first starts the total at zero.
Compare the [earlier probe](../9tl/README.md) for #431.

```sh
python3 -B rust/reports/9tm/verify.py
```
