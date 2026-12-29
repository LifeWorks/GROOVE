# Optimized Linux wheel pilot

[Receipt](receipts.tsv) · [Revision and parameters](jobs.tsv) · [Build and runtime evidence](378586.log.txt) · [Artifact hashes](SHA256SUMS) · [Interpreter status](installed-interpreters.tsv)

PBS 378586 at c44bd0f2 built the source archive, extracted it, checked
the contents and rebuilt the extension with the locked Python backend
and offline vendor tree. It installed the base and full profiles,
executed five real notebook cells and ran the independent host checks
under all five Kodiak CPython builds with the same optimized artifact.
Each interpreter opened the model and count table, checked the copy
and original, verified the ABI, and exercised the missing-file and
missing-profile paths.

The source, 91-file local wheelhouse, original logs and Python prefixes
remain under `target/pbs/378586.bcm11`. This is a targeted builder check,
separate from the frozen package set.
