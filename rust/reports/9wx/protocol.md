# Active reverse diagnosis for W08

Restrict the comparison to the affected independent Rust cuts from
[9uf/back.tsv](../9uf/back.tsv). Leave one-way, zero-rate, immediate
rewrites and passing trajectories alone. Count them from the old tables.
Use the exact archived declarations, input positions, seeds, contact rules
and original C++ executable from 317103. Recreate the Rust writer once
per affected case and require the original per-cut matched counts before
using a new comparison. Use the same 1e−10 absolute coordinate criterion,
state and partner checks, signed labels, association totals and GSL state.

For the control only, continue each affected Rust cut with a single
rate edit setting the C–B reverse rate to zero, the existing 9ud zero
control value. Keep the forward rate, coupling, free transition,
generator, positions and all other settings. [#130](https://github.com/LifeWorks/GROOVE/issues/130)
and [#451](https://github.com/LifeWorks/GROOVE/issues/451) predict that
the original C++ selector omits that channel at both reverse indices.
The control should reproduce the original C++ continuation on every
affected frame. Record the first change, all metrics and all failures.
No original result is overwritten. An unexplained residual requires
further investigation. The Rust release solver keeps the active rate.
