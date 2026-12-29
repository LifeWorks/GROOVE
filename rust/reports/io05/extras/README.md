# Installing the light Python environments separately

[Receipts](receipts.tsv) · [Metadata](metadata.txt) · [#676](https://github.com/LifeWorks/GROOVE/issues/676)

[378420](378420.log.txt) installed build 378417 (6b8b1584) with
[plots and notebook separately](probe.sh). Both installations passed
pip check. Both failed to load Analyzer. The plot environment lacked SciPy
and the notebook environment lacked pandas, NumPy, SciPy and Matplotlib.

[378422](378422.log.txt) at [0e5aca68](https://github.com/LifeWorks/GROOVE/commit/0e5aca68db90153776a9a0982d2104e625a4ffe5)
installed the wheel four times offline, using [one extra at a time](../../../pbs/io05_extras.sh).
No environment contained ioNERDSS. For each, [the test](../../../python/tests/pyextras.py)
read the license, matched the typing stub against the lazy public names,
compared the editor text with gui.py and checked data discovery and reading.

| Extra | Executed check |
|---|---|
| None | No NumPy, SciPy, pandas or Matplotlib. Clear message on a request for the optional Analyzer. |
| analysis | Five exact counts and sparse histogram times without Matplotlib. |
| plots | [Rendered distribution](distribution.png), every bar checked against the computed probability. No kernel installed. |
| notebook | [All five cells](../../../../docs/examples/analysis.ipynb) in a fresh separate kernel, two tables and a [900×300 chart](notebook.png). |

Submit [the focused driver](../../../pbs/io05.pbs) with `STAGE=pyextras`
and the exact revision to reproduce. These are development wheels.
The release wheel needs a separate offline installation check.
