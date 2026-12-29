# Installed baseline on Kodiak

[PBS 378506](receipts.tsv) ran on n048. The [job](baseline.pbs)
uses [the exact 0.5.0 wheel](../../io05/delivery/artifacts.tsv) and its
[locked wheel collection](../../io05/delivery/private-dependencies.sha256).
The source was the 0.5.0 tag peeled to
`5a41e07e026506c4230e843d0f038e2e330e4faf`. The probe was staged separately.
Its digest is in the [log](378506.log.txt). The portable script uses
`$HOME/workspace/BioJazz` in place of the absolute project root.

* [Declared extras](direct.txt) are wheel metadata. [Resolved distributions](profiles.tsv)
  come from pip's isolated, offline dry run with installed packages ignored.
  Counts exclude GROOVE and environment bootstrap packages. Only selected
  dependency wheels enter the byte total. The cache includes additional
  build and test tools. OVITO and PyMOL have separate host environments.
* [Explicit package edges](edges.tsv) record source positions for provider
  imports, the dynamic loader and calls to the compatibility adapter.
  One reference call may resolve many objects. No call frequency is inferred.
* The probe imported the installed version from PBS 378446 with interpreter
  isolation and bytecode writes disabled. Loading the three local facade
  classes left the provider absent from the loaded modules. Resolving all
  16 reference names then located exactly 14 provider objects. The original
  [identity assertions](../../io05/delivery/readback/pyapi.log.txt) and
  [installed workflow checks](../../io05/delivery/README.md) cover behavior.
* Reproduction uses the [probe](../../../tools/studio_dependencies.py) from
  the development checkout and the [job arguments](jobs.tsv). Pass the
  original `REVISION` to qsub and keep the fresh job directory. Full pip
  resolution JSON lives in `target/pbs/378506.bcm11/profiles`.
