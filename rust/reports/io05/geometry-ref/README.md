# Boundary replacement in ioNERDSS 2.2.5

[Issue #655](https://github.com/LifeWorks/GROOVE/issues/655) · [Receipt](receipts.tsv) · [378353](378353.log.txt)

The [original](before.inp) is the unmodified [replay input](../../../tests/fixtures/sites/replay/model.inp).
The isolated reference call `Simulation(project).modify_inp_file({"isSphere": True, "sphereR": 30})`
produced [an empty boundary section](upstream.inp) and the v0.4.1 solver
[rejected the deck](reference.txt). The [control](control.inp) replaces
the single water box with the two requested fields and changes nothing
else. The same [released checker](expected.txt) accepts it. The upstream
editor conditions insertion on the opposite of its box removal flag.
The original package and project were never edited.
