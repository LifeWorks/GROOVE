# Frozen analysis inputs

[Receipts](receipts.tsv) · [Input tarball](observations.tar.gz) · [Source manifest](manifest.tsv.gz) · [Checksums](SHA256SUMS)

[378401](378401.log.txt) and [378402](378402.log.txt) inspected available
results. [The inventory](inventory.sh) has a directory budget. This is a
selection of representative files, with no claim that they are the largest
on the cluster. [378404](378404.log.txt) used the [staging script](io_inputs.py)
to collect the original bytes. The archive makes them available without
the original cluster. SHA256SUMS refers to the uncompressed manifest and
compressed tarball. The manifest maps each member to the saved output
relative to the originating PBS area. Directory names are normalized for
discovery, with one DATA folder per saved segment.

* PBS 374447 supplies all 1,944 saved segments in the selected job, with
  three files each. These are separate analysis inputs, not 1,944 independent
  statistical replicates.
* PBS 376183 supplies two 1,001-step tables and histograms.
* PBS 377049 supplies two saved 500 × 500 transition matrices with lifetimes.
* PBS 378391 supplies the five saved geometric frames, original input and
  template. The input is named parms.inp for the standalone converter.

[378405](378405.log.txt) ran an [untimed preflight](preflight.sh) at
01681b10. ioNERDSS loads the first saved segment with an empty history.
GROOVE rejected the lifetime heading at line 3, which blocks other valid
tables. See [#673](https://github.com/LifeWorks/GROOVE/issues/673).
The measured runs must use the full unaltered archive including this case.
