# Locating the first difference for #359

[347651](receipts.tsv) compared solver `fcf4d5f3` and C++ 316507 using
driver `2548213c`. The original program with the extra pose output matched
the saved particle records and RNG at both cuts for each of six short-gap
starts. The [864 scalar comparisons](poses.tsv) use 17 decimal places
in scientific notation. See the [summary](summary.tsv).

The very first pose differs in 28 of 72 components, by at most
2.843e-14 nm. For example, the soluble center supplied as −0.465 nm
appears in the C++ pose as −0.464999999999975. The original coordinate
reader adds the requested displacement to the sampled center and
absolute sites. Rust previously kept the supplied center directly.
The second polar rotation amplifies this difference on both encounters.
The largest difference after restoring the center is 1.441e-11 nm on
the first encounter and 5.995e-8 nm on the second. Recheck the initial
placement and follow all six stages with the same archived inputs.
