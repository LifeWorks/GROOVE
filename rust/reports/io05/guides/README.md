# Executable user guides

[Receipts](receipts.tsv) · [Documentation](../../../../docs/README.md) ·
[Example driver](../../../tools/io05_examples.py)

* [378425](378425.log.txt) at 684ff254 ran [the literal CLI steps](check.sh)
  and [replay.py](../../../../docs/examples/replay.py). All files in both
  saved output directories matched, one stream at a time. The [CLI](cli.csv)
  and [Python](python.csv) exports differ in decimal formatting. The tables
  read back with exactly the same values, columns and dtypes.
* [378426](378426.log.txt) at b710b27e extracted the documented instructions
  using [the existing offline installations](pages.sh). The job checked
  the current solver sources against 378409 and Python package sources
  against 378424. The initial Python environment came from 378423.
  Bash and Fish ran the same CLI, model edit, SVG, batch, restart and
  statistical commands. The Python examples ran both fresh and continued
  simulations and the separate model object export. The guide created
  two more offline environments, read back the interpreter metadata, ran
  the documented launcher in Bash and Fish and matched both committed
  input streams. The final steps wrote GIF, MP4 and binary and JSON
  interchange files.

The interactive [event loop checks](../desktop/) supply the human-input
portion. The [extracted vendor build](../vendor/378424.log.txt) exercises
the offline builder referenced by the installation page. Original job
trees contain each directory and file. Portable logs abbreviate local paths.
