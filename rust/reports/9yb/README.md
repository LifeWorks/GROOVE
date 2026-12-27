# Changing the compartment population

[368053](368053.log.txt) ran the [two-point input](../../tests/fixtures/compartment/transit)
with two additions under [b87778b5](queue.tsv). Both original commands
completed. Both Rust commands rejected the combination before a step
(#481). The [table](turnover.tsv) retains the repeated endpoints and
statuses. The [archive](reference.zip) contains all 58 files including
the 20 numbered cuts and original streams.

For the ordinary rates, the [original sampler](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/check_for_zeroth_order_creation.cpp)
uses 0.6022 times rate times volume times step duration in seconds.
The volumes are the sphere of radius 24 nm for B and the remainder
of the 96 nm cube for A. The source rates 20 and 290 give comparable
means on the two unequal volumes. A free B may be removed before the
births. The initial counts 1,1 reach 15,5 at step ten.

The [target control](../../pbs/transfer_population.py) uses the original
`-1` option on the A source and B sink (#482). Each population starts
at one. No crossing occurs in the first frame, yet A goes to two.
No binding is possible. The original first
[setup](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/EXEs/nerdss.cpp) clears the monomer list unless the
type has a destruction rule. [Birth](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/create_molecule_and_complex_from_rxn.cpp)
and [passage](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/create_molecule_and_complex_from_transmission_rxn.cpp)
also condition updates on `canDestroy`. The A source thus sees a
permanent deficit and produces one extra A per step. The measured
endpoint is 11,0 (#483). Preserve this output and check a free
target independently on the Rust side.
