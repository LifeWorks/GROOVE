# Spherical transfer histories with mixed partners

Use the [9lh solver](../9lh/README.md), the [protocol](protocol.md)
and the [316507 reference](review/queue.tsv).
[346880 and 346881](receipts.tsv) stopped on the first continuation
window ([#338](https://github.com/LifeWorks/GROOVE/issues/338)).
Keep the saved trajectories for [four](BCDA/off.xyz.txt) and
[six](cross/off.xyz.txt) templates. A Rust continuation includes
the cut. C++ includes it in the count table but writes only subsequent
trajectory and observation rows. Driver `d8f9a398` checks the common
pose between segments, then accounts for these different windows.

| PBS | Histories | Native cuts | Serial rereads | Original C++ imports | C++ returns |
|---|---:|---:|---:|---:|---:|
| [346882](review/paired.tsv) | 24 | 48 | 96 | 24 | 48 |
| [346883](review/resident.tsv) | 36 | 72 | 144 | unavailable | 72 |

All measured comparisons pass. The [summary](summary.tsv) covers
60 A to B, 52 B to A, 26 C to D and 53 D to C transfers. There were
32 steps with multiple transfers. Repeated initial segments contribute
to these totals. In all 18 near-contact histories, both dimers were
present at steps one and three. The six release histories lost both by
step six. The other twelve kept both through step ten. The 36 cases
with residents have no fresh C++ parent because of
[#335](https://github.com/LifeWorks/GROOVE/issues/335). Both returns
used the original executable reading the Rust TX1 writer. The
[paired step three](review/BCDA-open-1/edit.txt) and [resident step
three](review/close-release-1/edit.txt) have matching GSL files
alongside them, as do the cuts at one and six.

The two native restarts end in byte-identical snapshots. The serial
comparisons cover counts, labels, all printed coordinates and generator
state. Only the C++ duplicate terminal row or frame is allowed. The
first direction checks include step one before the pause. The selected
directions apply from step four onward. These ten-step checks leave
the historical #87 exterior release and #167 state label cases open.

Recheck the trajectories, stored TX1 records, slot identities and
serial verdicts with `python3 -B rust/reports/9li/check.py`.
