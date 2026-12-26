# Catalysis of free implicit lipid states

PBS [370289](370289.log.txt) at `2bbb76f6` replays the spherical case from [369914](../9aae/README.md). The [raw C++ archive](../9aae/reference.zip) retains the inputs, ten cuts and separate box case that ended before an update. No successful C++ box continuation is claimed here.

The single channel evaluates the source density at search time. Each accepted encounter transfers one free lipid between states and leaves the catalyst mobile after projection and reflection. The [state table](globe.csv) ends with 14,997 U, three P and one A. The [observation](observed.csv) increments at 1, 5 and 8. The [bond counters](pairs.tsv) remain zero. Native v54 carries the extent. The original serial format carries every free state population and the observation when requested.

The [five paths](surface.tsv) reproduce 50 populations, 49 ordered XYZ frames, 49 observation timestamps and 45 generator states. These include direct simulation, step-one paired import, step-two standalone import, native continuation and stock return from Rust. The downstream reader correction is [separate](../9aal/README.md).
