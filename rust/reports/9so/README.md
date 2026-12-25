# First attempt at adding point templates with transition clocks

[355459](355459.log.txt) passed all 16 [fixed](fixed.tsv) segments.
[355468](355468.log.txt) passed the first [pause](child.partial.tsv).
In the [birth deck](child.inp) the default radius of 1 nm lies inside
the 2 nm binding radius. The [step log](events.tsv) stops at 3 and
the [placement log](placement.log.txt) shows why step 4 could not
complete. Retain this exit 1 under
[#420](https://github.com/LifeWorks/GROOVE/issues/420).
[9sp](../9sp/README.md) repeats both decks on the same solver with
an explicit radius for the child case.
