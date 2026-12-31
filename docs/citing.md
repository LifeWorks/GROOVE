# Cite a GROOVE study

Record the actual software you used. The [citation file](../CITATION.cff)
identifies the version in this distribution. A suitable software reference
for this source version is

> GROOVE contributors. GROOVE (version 1.0.0) [Computer software].
> https://github.com/LifeWorks/GROOVE

For a candidate, include the full source commit and describe it as an
unreleased build. For a published version link its exact release.
Do not infer a publication date or DOI from the version number.
Credit the original methods, upstream software and data used in the
study separately. See the [upstream record](../rust/UPSTREAM.md).

Include the archive name and SHA-256, source revision in `BUILD.txt`,
`groove --version`, optional Python package versions, execution mode,
profile, coordinates, model parameters, seeds and checkpoint lineage
in the reproducibility material. For parallel runs, add the MPI
implementation, ranks, worker counts and hardware. Archive the
[project and results](compatibility-policy.md#back-up-and-restore-a-study)
with their time units, filtering choices and plotting settings.
