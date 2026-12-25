# Isolating the slow adapter observations

Run 9nq at D = 0.001 using ae2e2cc3. Keep the original stock binary
and a second PBS-only rebuild of 316507. For a mixed pair the rebuild
chooses the membrane member as the orientation reference in
associate_box.cpp. Preserve the old comparison when the membership
flags are equal. Retain all 54 results for each method and their raw
and event tables. Require identical Rust results and placements.

Check the displacement and overlap counts of each step-two cut
against the pair table. For each accepted C++ import export again
immediately and repeat the cut through a native file. Compare all
eight fields since span and displacement appear in different order.
Require v51 exactly for a nonzero mixed or planar bin on these models.
Check the native state, generator state and pair table across the
repeated save. Count rejected inputs and continuation differences
separately. Preserve the step-one free sy to ap contact, the head
to pi and m2muh distances, both point states, three displacement
bins and equality of coordinates through step ten. Use the original
one-nm contact threshold for free sy and ap. Do not modify a solver
or use the experimental C++ result as a replacement reference.
