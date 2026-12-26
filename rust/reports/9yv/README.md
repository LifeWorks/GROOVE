# Clathrin template regression

[368622](368622.log.txt) at [2ee20802](queue.tsv) passed all 350 enabled coupled tests including the [asymmetric model](../9yr/README.md). The 41 prior ignores are unchanged. The [clathrin test](../../tests/coupled.rs) keeps cd2, D=14 and the moved cd1 as valid changes under #492, with an absent site, a negative diffusion and an oversized arm checked separately. The original failure under #493 remains in [9ys](../9ys/README.md).
