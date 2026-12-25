# Stop and restore with an explicit intermediate cut

[347860](receipts.tsv) passed the 29 plane tests on `9ed49c77`.
The original and active on-rates coincide, so an import through both
edits can refer to two writers with different surviving encounters.
The test under [#364](https://github.com/LifeWorks/GROOVE/issues/364)
requires the stage diagnostic and then imports the distinct stopped
cut before restoring the active rate. Compare that path with the
uninterrupted native continuation. [347867 and 347868](ci/receipts.tsv)
passed 864 serial and 752 functional tests.
