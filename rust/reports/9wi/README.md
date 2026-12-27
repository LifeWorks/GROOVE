# Serial time origin on restart

[365909](365909.log.txt) tested `2187b8f4`. The [exact control](../../tests/gsl.rs)
then all 19 GSL tests passed. The focused test is included in the 19.
See [queue and options](queue.tsv) and [receipt](receipts.tsv).

[#458](https://github.com/LifeWorks/GROOVE/issues/458) affects a file
whose elapsed time is inconsistent with extending the current timestep
back to iteration zero. [read_restart](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/io/read_restart.cpp)
restores the step and elapsed seconds independently. The original
[writer](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/io/write_restart.cpp) adds the time spent after this
cut to the loaded time. On the earlier Rust implementation the absolute
iteration was multiplied by the current step duration.

The control changes only the saved time in a private copy of the existing
labeled pair cut. At step 1 the time is 20 microseconds. With 1 microsecond
steps, the next two times must be 21 and 22 microseconds. Native and serial
returns agreed on counts, histogram, dimers, bound pairs, events and
trajectories. The unmodified fixture retained its native layout. The
[rank](../9wj/README.md) and [reader](../9wk/README.md) checks are separate.
