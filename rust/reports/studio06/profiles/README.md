# Independent installs before the desktop change

[PBS 378516](receipts.tsv) used [8c8ddff5](jobs.tsv).
The [log](378516.log.txt) includes offline resolution, executed stages
and the exact wheel digest. The [profile table](profiles.tsv) describes a
development build. Compare only the selected third-party packages here.
[The previous release](../audit/profiles.tsv) used a release build.

* [Four installations](../../../python/tests/studio_profiles.py)
  check for the absence of the distribution, module and imported provider.
  The plain base used no Python dependencies. It saved a model edit to
  a new file, retained the source, launched explicit streams 123 and 124
  and resumed without a new seed. The two checkpoints and joined counts
  equaled the direct controls.
* Analysis, plots and notebook read the same two replicas. All three
  wrote [the same summary](summary.csv). The chart check used actual
  heatmap cells. The [kernel exercise](../../../python/tests/pynotebook.py)
  checked five [trusted cells](../../../../docs/examples/analysis.ipynb),
  two HTML tables, a [900 × 300 figure](notebook.png) and the expected
  missing-run error.
* A separate full install resolved the 84 third-party wheels offline.
  pytest was added only after the clean install for the existing assertions.
  [All 16 names](../../../python/tests/pyapi.py) and
  [the original media controls](../../../python/tests/pymedia.py) passed.
  [Standalone media](../media/) has separate installations and results.
