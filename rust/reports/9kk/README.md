# Common translation before testing the projected join

[342528](wall.tsv) at `04235361` improves on [9kj](../9kj/README.md)
from 28 to 164 exact fresh paths. Counts and generator match for 170.
All 192 native splits and returns match the Rust parent. 166 C++ imports
agree. [342532](groups.tsv) reproduces all 96 centered paths.
In seed 17, 3 nm clearance, held entry and separation 1.05 nm,
both engines form a bond with different partners. Preserve
[#313](https://github.com/LifeWorks/GROOVE/issues/313).

[342536](342536.log.txt) and [342543](342543.log.txt) exit 101.
The Rust fixture had changed the two center exclusions as well as
the transfer rate. [#314](https://github.com/LifeWorks/GROOVE/issues/314)
is corrected at `f45990e9`. [342676](control/342676.log.txt)
passes the original step-1 seed 1 regression and the full serial
suite of 804. The [next pass](../9kl/README.md) tests the merged pose.
