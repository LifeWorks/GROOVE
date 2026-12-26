# Recheck conditional assembly fixtures

[369063](369063.log.txt) passed all 21 enabled assembly tests at [21ff7ab7](queue.tsv). One original-population test remained ignored. After the [failed serial run](../9zg/README.md), the [same trimer and clathrin mutations](../../tests/assembly.rs) now have to load, initialize and step. Removing the A occupancy requirement leaves different requirements on C. A change of the on rate can distinguish a clathrin guard involving leg 2 from another involving leg 3. C++ [chooses distinct conditions by specificity and order](../9xb/README.md).

The new exact trimer duplicate must report ambiguous site conditions. All original negative cases for duplicate clathrin guards, geometry, reverse rates outside the 1% pool, transition sizes and invalid rates remain. This changes the validation for #499 only. The solver and reference files are unchanged.
