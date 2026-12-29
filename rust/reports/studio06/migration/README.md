# Static migration and controlled results

[PBS receipt](receipts.tsv) · [Revision and inputs](jobs.tsv) · [Driver log](378568.log.txt) · [Mapping](../../../IONERDSS_API_MAPPING.tsv)

The [static checks](../../../python/tests/studio_migrate.py) export only
the notebook paths in the [tagged inventory](../../io05/audit/tutorials.tsv)
from `763dfe8c96d405b0694953342607260b551f97aa`. All 13 original hashes
match. Across 81 code cells there are 14 ordinary import edits, eight
compatibility import edits, one review notice and six unsupported deep
imports. An import can have several names. A review notice can accompany
an edit. [Per-file totals](tutorials.tsv) include both file digests.
[Events](tutorials.json) identify exact cells, lines and cautions. No
tutorial was executed or republished. The second conversion was byte-stable.

A fresh base environment exercised both interfaces, preserved text,
comments, different encodings, notebook outputs, metadata and paths.
Project tests include conflicting requirements, mixed imports, links,
a script designed to fail if run and a local `groove.py`. They verify
that the inspected project never ran.

[The controlled comparison](../../../python/tests/studio_migrate_pair.py)
uses the [published examples](../../../../docs/migration-examples/) and
[the existing five-frame run](../../../tests/fixtures/io05/one/). Only
these reviewed examples execute. The driver verifies the sole source
change before execution. The original interpreter is the isolated v0.5.0
full environment from PBS 378446 with the pinned provider. The converted
example runs in a clean notebook installation without that provider.
Two scripts and two isolated kernels gave [equal times, composition
counts and copy counts](comparison.json). Each matched the input
independently. The complete executed notebooks remain in the job directory.
