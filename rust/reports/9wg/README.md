# Standalone free change on existing points

[365005](365005.log.txt) and [365011](365011.log.txt) on
`6679ec99` both exited 101 at the new shared-label assertion.
The initial declaration of touch is a contact with zero baseline.
A later free change reuses this name. The test expected two while
the recorded count increased from zero to one. Keep these outcomes
under [#456](https://github.com/LifeWorks/GROOVE/issues/456).
The new dispatcher in [#455](https://github.com/LifeWorks/GROOVE/issues/455)
needs the corrected control before acceptance.
