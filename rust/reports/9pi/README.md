# The first dynamic point origin

[348635](348635.log.txt) stopped in the Python comparison before
the first MPI launch. The [original two files](samples.zip) describe
the same step 1 of the renewal case with seed 1. The leading RX1
field is a checksum. [#391](https://github.com/LifeWorks/GROOVE/issues/391)
records the earlier interpretation of this field as the step.
The corrected decoder found the same eight live IDs, 0–3 and 20–23,
and next ID 24 in both records. Keep the two header-only tables
and repeat the [original protocol](protocol.md) at `6b417b2c`.
