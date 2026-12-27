# Soluble copies before, or alongside, new binding products

[PBS 367520](367520.log.txt) at [48b2f2cd](queue.tsv) passed all
33 [rigid rate tests](../../tests/rigid_rates.rs), including the two
failures from [9xn](../9xn/README.md). The [original parameter reader](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/parser/parse_input.cpp)
handles the reactions independently of the newly declared templates.
[Initial placement](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/system_setup/generate_coordinates_for_restart.cpp)
iterates all new templates. [extend_bodies](../../src/input.rs) now
counts only newly declared binding products in the first pass, then
validates the complete model including every new template.

The parent has A, B and C and one live A-B bond. The first route
introduces D with the A-C product. The second introduces D before
either new product. The comparison also places the A-C declaration
before D. The immediate cuts retain the old poses, links and IDs,
and append IDs 3 to 5 with x in U and y in P. Each route then
introduces the partner for D and edits the A-C rate. Through step
ten the ordered and combined paths have the same links, counts,
observations, trajectories, final coordinates and generator. Each cut
compares native and serial-format origins and immediately reopens
the new native output.

The negative test for remapping a catalyst to the resident B remains
a rejection. It now identifies the incompatible release rate on the
existing product. The duplicate expression, unknown label and ambiguous
label checks remain in force.
