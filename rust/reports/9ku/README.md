# Free contacts on two-site bodies with births

[344262 in 9kq](../9kq/queue.tsv) changed 47 of 186 checkpoint
rows relative to [9jn](../9jn/README.md). The same driver on adjacent
solver commits reproduced the entire earlier file in
[344512](before/turnover_components.tsv) at `7e9a2ced` and the new one
in [344524](after/turnover_components.tsv) at `3822f901`. This is the
mobility correction for [#309](https://github.com/LifeWorks/GROOVE/issues/309).
Keep the difference in the fifth comparison. Use the new file as
the reference for later versions under
[#320](https://github.com/LifeWorks/GROOVE/issues/320).

## Distributed records

[345046](ranks/345046.log.txt) compared [all birth histories](ranks/ranks.zip).
All six layouts including the immediate step-3 repartition agree.
Only retained contact counts and the corresponding component digests
change, in [19 box and 28 sphere rows](ranks/steps.tsv).
Every existing channel keeps its weight and probability. All particle
poses, links and [36 interval summaries](after/turnover.tsv) agree.

Counting each physical frame once, the [414 extra channels](ranks/contacts.tsv)
include 28 between sites now on one component and 386 across distinct
components. All sites were free at the preceding frame and remain
free. None was born on the sampling step. For both ends compute
relative mobility using the centers from the prior frame. For a
component of n equal members the translational coefficient is 20/n
and the rotational coefficient is 0.2/n³. Add the change in mean
squared site displacement from rotation over 0.3 microseconds.
The resulting diffusion and initial separation agree with every
record. The after-join coefficients disagree on all 414.

In the first box frame 0(c) binds 1(q). For 0(q) and 1(c), relative
diffusion changes from 40.711419 to 20.091727. The stored distance
is 0.922179911 nm and survival is 0.234033919. The reverse sites
are on one complex until release. Reconstructing the contact does
not make a new independent diffusive pair while they remain linked.

## Serial check

The [protocol](protocol.md) keeps [344709](serial/344709.log.txt)
where C++ stopped before the first step. For the 24 nm box the
[log](serial/birth_box/cpp.log.gz) gives Rmaxlimit 29.7082 nm (#214).
The separate controls use 96 nm sides or radius 60 nm and a volume
source rate divided by 64. The mean stays 2.5. The [second attempt](enlarged/344831.log.txt)
stopped at box seed 7. Its two free sites are only 0.347362 nm apart
in the printed initial frame, below 0.729108 nm. [345038](control/345038.log.txt)
preserves this rejection in all three versions
([#321](https://github.com/LifeWorks/GROOVE/issues/321)).

In the 15 other starts, [both C++ references](control/serial.zip)
retain the free reverse channel on every first-step join.
The earlier Rust version omits all six. The corrected and fifth
versions match weight, survival and distance in all six plus 18
channels in nine no-join controls. See [per-site results](control/serial.tsv).
These serial seeds and volumes are independent of the MPI inputs.

[345138](review/345138.log.txt) rechecked the archives at `31fb2db3`.
[345130](review/345130.log.txt) passed 27 turnover tests, including
the six joins through native and serial exchange. [345149](review/345149.log.txt)
passed 18 addition tests. [345159](review/345159.log.txt) and
[345169](review/345169.log.txt) passed 807 serial and 697 functional
tests. The counts overlap. See [the verification commands](../../TESTING.md#two-site-mobility-after-births).
