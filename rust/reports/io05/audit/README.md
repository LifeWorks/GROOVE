# ioNERDSS 2.2.5 source inventory

The reference is [763dfe8c](https://github.com/JohnsonBiophysicsLab/ionerdss/tree/763dfe8c96d405b0694953342607260b551f97aa).
See the [manual reference check](online.tsv), [PBS receipts](audit.tsv)
and [inventory tool](../../../tools/ionerdss_upstream.py). All source
scans read the tag directly. They import no ioNERDSS modules. The
checkout at d2149a42 changes only one tutorial. In particular the
inventory of that notebook uses the earlier tagged content.

- [Module manifest](modules.tsv) records file digests, non-private
  definitions and static imports for 126 packaged Python files, 39
  developer test files, five benchmark modules
  and the setup shim. The [definitions](definitions.tsv) give line ranges,
  parameters and syntactic call targets. A call through an alias still
  needs a human reading of the dispatch. Nested implementation functions
  are covered by the containing body. Empty fields use a dash.
- [Public imports](exports.tsv) records all 16 lazy names separately.
  The version attribute is package metadata. [Pages](pages.tsv) and
  [notebooks](tutorials.tsv) record the reviewed files. Candidate calls
  are lexical matches, including some coincidental names.
- [378337](378337.log.txt) counted the definitions. [378339](378339.log.txt)
  checked the normalized inventory against the first capture and then
  reproduced [#654](https://github.com/LifeWorks/GROOVE/issues/654).
  Both jobs identify the audit script by SHA-256 in their logs. Their
  checked-out solver baseline was 895ab88a. The independent test solver
  was the serial executable from v0.4.1.
- [Earlier examples](docs-041.tsv) preserve 377806, the temporary extractor
  that counted two Bash blocks instead of three, and the corrected 377808
  check of the Bash, Fish and Python examples. [The earlier comparisons](../../ionerdss/README.md)
  provide the numerical evidence.

## Recheck

From the GROOVE root, on a compute node with Python 3.12, set
`IONERDSS_SRC` to the separate reference clone, with tag v2.2.5 and the
packaged modules, developer tests, benchmark Python scripts, website
Markdown, project metadata and tutorial notebooks present. A filtered
clone requires local copies of the tagged objects on an offline node.

```bash
scratch=$(mktemp -d)
python3 -B rust/tools/ionerdss_upstream.py --local "$IONERDSS_SRC" --inventory "$scratch"
for name in definitions exports modules pages tutorials; do
  cmp "$scratch/$name.tsv" "rust/reports/io05/audit/$name.tsv"
done
```

For a manual check from a connected host use
`python3 -B rust/tools/ionerdss_upstream.py --online`. A change returns
status 1 and prints `review` without moving a pin or fetching into a
working branch.

For the replicate check, follow [the existing replay example](../../../examples/ionerdss_workflow.py)
with indices 1 and 2 in a fresh directory. Compare both final checkpoints
with two direct controls using seeds 1 and 2. The first control matches
both directories. The second control differs. All three tabular outputs
happen to agree across the four runs. They alone cannot establish
independence.
