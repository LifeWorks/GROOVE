# Running the notebook as a user

[Notebook](../../../../docs/examples/analysis.ipynb) · [Harness](../../../python/tests/pynotebook.py)
· [Log](378373.log.txt) · [Scheduler](receipts.tsv)
· [Test revision](https://github.com/LifeWorks/GROOVE/commit/0ef1534a1646bc628c00fe0bdb8fb75e2550851e)

PBS 378373 verified source identity with [the installed wheel](../python-api/README.md)
from 378372. A separate Python 3.12 kernel with its own configuration ran
all five code cells in order, using only the existing [377792 tables](../../../tests/fixtures/io05/one/DATA/).
The check compared exact series, the conserved count of three, a 20×20
matrix, two rendered tables and the expected missing-run exception. The
plotted points equal the pair series. The display contained one decoded
900×300 figure with nonconstant pixels. The full executed notebook stays
in `target/pbs/378373.bcm11/executed.ipynb`.

![Counts and distribution as rendered by the clean kernel](notebook.png)

## Migration coverage of the 13 source notebooks

[Source paths and hashes](../audit/tutorials.tsv). Each row identifies
the corresponding workflow, independent of these notebooks' source data.
This mapping makes no claim that the original notebooks ran unchanged.

| Notebook stem | Route and applicable contracts |
|---|---|
| 1ihm | Model object, explicit executable and summary through M04, M06, X03 |
| 4yd9 | Model input and maximal size series through M06 and A09 |
| ionerdss_dodecahedron_tutorial | Geometry and deck export through M05, launch through X03 |
| ionerdss_tutorial_5l93 | Standard model, analysis and Simularium through M06, A09, V05 |
| ionerdss_tutorial_6bno | A09–A11 and the four V01 figure methods |
| ionerdss_tutorial_geometric_regularization | Optional upstream model objects and advanced imports, M06–M08 |
| ionerdss_tutorial_ovito_gif | Separate OVITO environment, V06 |
| ionerdss_tutorial_pdb_validation | Object and alignment contracts M06–M07 |
| ionerdss_tutorial_simularium | File exchange through V05 |
| ionerdss_tutorial_trajectory_movie | Headless movie and file checks through V04 |
| ionerdss_tutorial_with_proaffinity_8y7s | Ordinary analysis through A09. Specialized sidecar M09 stays unverified and unsupported. |
| quick_start_6bno | Optional object-model entry M06 |
| troubleshoot_structure_validation | M07–M08 with the optional package's direct imports |
