# Motion retries account for the 65 discrepant paths

[348026](348026.log.txt) used a [PBS-only change](../../pbs/series_motion.py)
on `9540c5d1`, driver `42226c97`. Each of the 65 starts had a retry
in the explicit membrane sweep strictly before the first different
conversion. The switch controls only the call to
[sweep_plane](../../src/assembly/cluster.rs). The default solver still
performs its final overlap resolution. The compatibility sweep retries
in visit order and draws all six motion axes, including inactive axes.

Enabling the sweep in ordinary mode reproduced the compatibility
path for all 65. Disabling it in compatibility mode reproduced all
65 default paths. Both directions matched every printed XYZ frame
(1,430) and subsequent generator record (1,300). The [table](motion.tsv)
retains all paths. [check.py](check.py) verifies each comparison
against the selected 9nl subset. This explains the discrepant validation
under [#373](https://github.com/LifeWorks/GROOVE/issues/373).
Keep the production defaults, 9nj and 9nl as recorded.
