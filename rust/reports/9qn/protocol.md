# Measure the native and text coordinate differences in 349239

Keep all 14 pairs of origin cuts. Read the one-rank domains and
complex records from both methods and require the exact digests in
[9qm](../9qm/rigid_origins.tsv). Archive these streams. Compare the
time, ID, member type, component, site state and partner fields
exactly. At the cut test the explicit round trip from stored offset
to absolute site coordinate and back to an offset. Count changed
scalar offsets and how many of those equal this reconstruction.

Over the whole segment report maximum absolute differences for
centers, site offsets and absolute site positions in nm. Keep the
complex bond types, bonds and names exact. Compare their coordinates
and rotation quaternions separately. Account for both signs of a
unit quaternion. Report absolute maxima without altering the strict
verdict or the inputs. Check the same results using only the saved
streams, including their hashes.
