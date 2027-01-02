# Cite a GROOVE study

Record the actual software you used. The [citation file](../CITATION.cff)
identifies the version in this distribution. A suitable software reference
for this source version is

> GROOVE contributors. GROOVE (1.2.0) [Computer software].
> [GROOVE v1.2.0](https://github.com/LifeWorks/GROOVE/releases/tag/v1.2.0)

Include the full build revision. If a 1.2 reader analyzed 1.1 simulations,
record both revisions, the plan ID, chosen columns and rows, and which
column was specified before the experiment.

The 1.2.0 downloads use [build 4109a8ec2c24](https://github.com/LifeWorks/GROOVE/commit/4109a8ec2c2420a5204c9c2671dd09a466578719).
The 1.1.0 downloads use [build ee2ac44c38bd](https://github.com/LifeWorks/GROOVE/commit/ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37).
The 1.0.0 downloads use [build 1820bcf9a368](https://github.com/LifeWorks/GROOVE/commit/1820bcf9a368aedaa2b65562fa4afd32ddc14c53).
For other releases link the version you used. Identify any unreleased
build by its full source commit.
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
