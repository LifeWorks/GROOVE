# Four grouped free switches before migration

PBS [366942](receipts.tsv) ran [218b553d, driver d9715267](queue.tsv).
The [original archive](original.zip) retains each model, template,
initial coordinates where used, step-one C++ files with the generator,
copy numbers and the Rust diagnostic. The inputs reuse the
`site_switch` and four-site `wide_states` models at seed 17.
Exit zero confirms that the runner reproduced the [four
rejections](grouped.tsv), including the two explicit export limitations.

## Distinguishing one rate from two channels

[Conditional merging](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/classes/class_bngl_parser_functions.cpp#L734)
uses the reaction type and the active reactants. Different sets of
ancillary requirements append rates to the same forward ID. The product
of the first declaration stays fixed. Another target for the identical
source and requirements does not create a second independent choice.
[The free selector](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/find_which_state_change_reaction.cpp)
overwrites the selected rate for each match. The [caller](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/check_for_unimolstatechange_reactions.cpp#L121)
draws once after selection. Distinct sites retain template order.

For x and y initially U, the guarded x conversion requires y=U.
Placing a zero-rate default last leaves x unchanged, then y converts
at step one. Reversing the declarations changes x at step one and y
at step two. The disjoint case reaches the second x rate at step two.
The rigid case changes both copies of x and binds at step one.

## Original total field, #464

All three independent writers emit four state columns and four
template species but `numTotalSpecies = 3` and a reaction header
`2 2 0 0 0 3`. The original rigid model has eight states and one
binding product and reports 8. The parser decrements the total on
merging each additional condition even though free changes never
allocated a new binding product. [parse_input](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/parser/parse_input.cpp#L280)
publishes that value. Keep [#464](https://github.com/LifeWorks/GROOVE/issues/464)
open on C++. [9xf](../9xf/README.md) covers the compatibility decision.
