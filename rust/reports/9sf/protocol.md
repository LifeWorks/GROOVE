# Same-step templates before and after each rate edit

Run the complete [9sc](../9sc/protocol.md) comparison on both solver
commits. Retain all 16 prior fields including the original cross-time
hashes and order verdict. Require the same values as before on every
row. Add three independent checks to resolve #414.

1. Compare the full template bytes of the parent with those of an
   immediate save at the new rates, before advancing the simulation.
2. At the time of restoration compare the full template bytes immediately
   before and after the reset. No exclusion of transition data is permitted.
3. Require the entire reaction section after restoration to match the
   initial reaction section, and keep the three native/text comparisons.

Continue to require the exact initial rejection cause for each refusal.
Independently verify all cross-time differences in a434f77b using the
[9se](../9se/protocol.md) recorded lines and the corrected slot columns.
