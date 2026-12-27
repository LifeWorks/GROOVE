# Active transfer sites in the original implementation

[PBS 367898](367898.log.txt) used [704b3b97](queue.tsv), the
[existing two-point fixture](../../tests/fixtures/compartment/transit)
and the unchanged executable from 316507. The [driver](../../pbs/transfer_site.py)
supplies U and P for x and requires P on both sides. Only the initial
state changes. See the [table](active.tsv) and
[58 original files](reference.zip), including both models, full
trajectories, all ten numbered cuts with their generators, and logs.
The capture succeeded. Both initial Rust commands returned 1 at line
23 before any integration (#478).

## Original state selection (#479)

At seed 123 the first particle goes from A at 24.5 nm to B at
23.5 nm at step one in both cases. In the unmatched input neither
particle has the required state. Both directed declarations in the
serial files name P. [The selection code](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/check_compartment_reaction.cpp)
uses the molecule type, relative site, distance and rate, without
a source-state test. An inactive U site must stay on its own side.

## Original product count (#480)

Use the eligible control in isolation. Both B particles have state P
at step one. The record of the newly arrived particle is
`2 0 1 1 P 0`. The other site reads `3 0 1 1 P 0`. B has base species
2 and P has state index 1, hence both species must be 3. The counts
A(U), A(P), B(U), B(P) are 0,0,1,1. The correct row is 0,0,0,2.
Step two shows the same discrepancy in the other direction.
[The initializer](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/initialize_molecule_after_transmission_reaction.cpp)
sets the base species, then updates the label and local state only.
[The counter](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/perform_transmission_reaction.cpp)
increments the stale absolute species. The [rule records](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/classes/class_Rxns.cpp)
use base and label separately by design. The defect concerns live
particles. It is independent of #167, which concerns spectator sites.
