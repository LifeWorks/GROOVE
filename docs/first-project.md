# Run your first project

Use this five-frame example to check your installation before opening your
own data. It has three molecules, two sites per molecule, a reversible
reaction and saved starting coordinates. Use an empty working area you
can write to. Keep the installed application directory unchanged.

## In GROOVE Studio

1. [Unpack the Linux desktop](studio-installation.md). Start
   `bin/groove-studio`. On the welcome page choose **Create example copy…**
   or press **Ctrl+I**.
2. Accept the suggested **new** directory or press **Alt+L** and enter
   an unused path. Press **Enter**. A folder that already exists stays
   untouched. Choose another path if Studio asks you to check the destination.

![Choosing a new, writable directory in the native window](../rust/reports/stable10/first-run/new-project.png)

3. Open `model.inp` in **Model** and press **F4**. The project includes
   `A.mol` and `coords.txt`. Expect one molecular type and one reaction.
   This checks the input files. The simulation still needs to run.
4. Press **Alt+3** for **Simulation**. Keep the restored coordinates,
   one replica and the original model endpoint. Press **Alt+S**, then
   **Ctrl+A** and enter `123`. Press **F8** to review the run. Check
   the coordinate file and seed. Press **F9** to start.
5. When the run completes, open **Analysis** with **Alt+5**. Keep
   `A(c)` selected. Look for the five values below. Press **F7** to
   export the current series. The first export goes into `export-001`
   in your new directory.

![The five recorded values of A(c) in the native analysis view](../rust/reports/stable10/first-run/analysis.png)

Keep `runs-001/1/run.json` and the `DATA` directory. In `export-001`
you will find `counts.csv`, `counts.svg`, `counts.png` and
`provenance.json`. The figure uses microseconds. The CSV uses seconds.

## In Bash or Fish

Use a [serial or desktop installation](getting-started.md) with `bin` on
your search path. On Kodiak, run simulations in a [PBS allocation](kodiak.md).
Start in a different, empty directory. These commands use the identical model
and produce a separate run with a simple `DATA` folder.

```bash
groove --version
groove doctor --json
groove model example --out workspace
groove check workspace/model.inp
groove run workspace/model.inp -c workspace/coords.txt -s 123 --out DATA
groove analyze counts --column 'A(c)' DATA/copy_numbers_time.dat > counts.csv
groove plot counts.csv --y 'A(c)' --title 'Free c sites' --y-label 'Copies' --ylim 0 4 --out counts.svg
```

## Check the result

| Time in seconds | Time in microseconds | Free c sites |
|---:|---:|---:|
| 0 | 0 | 3 |
| 0.0000003 | 0.3 | 2 |
| 0.0000006 | 0.6 | 3 |
| 0.0000009 | 0.9 | 2 |
| 0.0000012 | 1.2 | 3 |

[Reference CSV](../rust/reports/stable10/first-run/counts.csv) ·
[Edit and continue the example](studio-tutorial.md) ·
[Back up the experiment](compatibility-policy.md#back-up-and-restore-a-study) ·
[Diagnose a difference](troubleshooting.md)

One reference trajectory checks installation and replay. Use independent
seeds for new [replicas](reproducibility.md).
