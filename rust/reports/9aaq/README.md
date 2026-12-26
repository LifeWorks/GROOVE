# Original parser and output controls

PBS [370629](370629.log.txt) compared C++ 316507 with Rust `c18fcf66` using
the [driver](../../pbs/input_options.py) at `95244e37`. The solver exit
values are recorded in [options.tsv](options.tsv) even when the capture job
succeeds. The [original files](originals.zip) include templates, inputs,
the initial XYZ, process logs, and the completed tables and states.

The stock default periods are 10, 10, 10, 2, 2 at nItr 21. A compartment
radius enables its region without a separate flag. The descriptive parameter
block and centered transition and overlap declarations are accepted. All six
finish in C++ and all six are rejected by the old Rust input reader.
The radius-only sphere initializes, but stock does not finish. Preserve its
nonzero result. Its completed trajectory is unavailable. See [9aar](../9aar/README.md)
and [9aau](../9aau/README.md) for the corrected comparison.
