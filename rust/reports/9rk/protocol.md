# Compare original and reconstructed bond sequences

Use the [9rg](../9rg/README.md) inputs with two binding products
in both shapes, all four seeds. Retain both the original conversion
and a separate control after deleting just its declaration. Run the
original horizon and one extended to 40 steps. At each cut 1–10
compare the direct native state with a load from the text and GSL.
Compare each suffix to the full run. Report exact matches separately
from permutations of the bond rows. Preserve all differing snapshots
in a deterministic archive. Check every field outside the reordered
bonds, including RNG, state and transition tables. The strict job
fails for any non-identical save or continuation.
