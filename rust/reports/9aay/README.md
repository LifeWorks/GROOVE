# Serial cuts after recorded point removal

[371293](371293.log.txt) reproduced [#535](https://github.com/LifeWorks/GROOVE/issues/535)
on `814f3023`. The [original executable](queue.tsv) from 316507 and
native Rust completed the existing first-step deletion with four
tracked types. Preflight rejected export and both stock cuts. The
[original files](original.zip) include the unchanged coordinates, the
input with tracking, two cuts, paired streams and C++ outputs.

`f7de4087` checks historical transition counts after ID restoration.
A recorded size and lifetime can outlive the last member of a type.
The validation uses IDs issued by the cut and bounds the contribution
of the removed type by its initial population and eligible births.
Point components have at most two members. Untagged ambiguity still
requires RX1. The [focused test](case.txt) also removes the last
partner on a release with a nonempty history. It checks the initial,
bound and post-release states, both with and without the ID record,
and rejects fabricated sizes and totals. [371331](371331.log.txt)
passed [29 turnover tests](module.txt) with two explicit skips.

[371342](371342.log.txt) used that correction on `7dfa1a21` and reused
the original files. All six continuations completed. Preserve the
[initial comparison](initial.tsv) and the [archived outputs](returns.zip).
[#536](https://github.com/LifeWorks/GROOVE/issues/536) incorrectly
expected the same observation and transition schedules in every file.
The C++ continuation appends both after the cut. Its observation
file has no new header. Rust also records the cut, and both programs
include the cut in the copy counts.

[371371](371371.log.txt) used [the corrected reader](../../pbs/death_times.py)
from `30a6b937` to review those exact files. The [eight rows](cuts.tsv)
include the original and fresh controls, two stock imports, two RX1
imports and two C++ returns. Both step 1 and step 5 agree on every
scheduled block, pose and generator. The Rust native snapshots match
exactly. C++ has no native snapshot column. The checker requires each
duplicate C++ terminal record to match before counting it once.
For this fixture Rust and C++ have identical recorded tables without
a binding event. The nonempty history is the separate release test.

Use [queue variables](queue.tsv), [receipts](receipts.tsv) and
[driver](../../pbs/death_times.pbs). A new comparison can use a clean
revision containing both fixes without `STOCK_JOB` or `REVIEW_JOB`.
When a saved job is available, the latter mode checks the original
solver revision and uses the saved results without rerunning either
simulation.

[Original log copies](original-logs.zip) retain terminal spaces and final blank lines stripped from the displayed text logs.
