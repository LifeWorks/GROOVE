# Original axial declarations outside the previous Rust subset

[369113](369113.log.txt) at [4ba9e7f9](queue.tsv) runs three declarations through the unmodified 316507 executable and the Rust CLI. The [driver](../../pbs/axial_scope.py) reuses the 988.19 fixture, contact geometry and seed 17. The [table](scope.tsv) records all statuses and population rows. The [54-file archive](reference.zip) contains inputs, original trajectories, counts, checks at every step, random states and both logs. Exit zero means the observation job completed. Rust rejected all three.

- #500 uses a forward-only binding arrow with no reverse rate. The original has no reverse reaction for this product.
- #501 supplies state P of a U/P promoter site and selects that state in the binding rule. The original prints the two free state columns, free R and the bound product.
- #502 displaces the A site by 0.25 nm in x and moves its center by the opposite amount. The original retains the offset while the contact uses the original 2 nm site separation. Both promoters have zero rotation.

All three original runs form a bond on step 1 and keep it through step 5. [Template setup](../../../src/system_setup/determine_shape_molecule.cpp) constrains transverse diffusion. [The complex](../../../src/classes/class_Molecule_Complex.cpp) carries the promoter flag into [contact selection](../../../src/reactions/check_bimolecular_reactions.cpp). [Association](../../../src/reactions/associate_box.cpp) uses the x displacement for a pair of promoters and installs the reverse index only on reversible products. These are real W06 gaps. The existing free conflict rule in #80 remains in force.
