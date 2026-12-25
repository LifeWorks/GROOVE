# Plane-first declarations

Use the actual plane endpoint when applying the chosen product state
and reconstructing previous contacts. Keep declared geometry, normal
vectors and angles aligned with each reactant. Reject a conversion if
the catalyst changes between sides.

[347457](347457.log.txt) at `81eb28ac` reached a second order assumption
in the angle check. The compiler identified only the plane-first
adapter bond as a mixed reaction. [#356](https://github.com/LifeWorks/GROOVE/issues/356)
records that input. Solver `8cae5526` includes the plane-first converter
and uses the corresponding soluble diffusion. [347458 to 347460](ci/receipts.tsv)
passed 21 directed, 856 serial and 744 functional checks. See
[9ml](../9ml/README.md) for both declaration orders in the serial program.
