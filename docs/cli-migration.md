# Moving existing command lines to GROOVE

Old scripts may keep their current commands. The application also exposes
a single serial front end. Subcommands that launch the solver use the
existing input reader and solver flags.

| Existing entry | Optional replacement | Notes |
|---|---|---|
| `nerdss-rs -f model.inp -c coords.txt -s 123 --out old` | `groove run model.inp -c coords.txt -s 123 --out direct` | Use different output directories. These produce equal native checkpoints. |
| `groove -f model.inp --check` | `groove check model.inp` | Neither starts a run. |
| `groove -f model.inp -r first/restart.rsdat --out second` | `groove restart model.inp -r first/restart.rsdat --out second` | A native checkpoint keeps its random stream. Retain the historical archive flags for C++ files. |
| `nerdss-data counts --column 'A(c)' old/copy_numbers_time.dat` | `groove analyze counts --column 'A(c)' direct/copy_numbers_time.dat` | Identical CSV. Quote punctuation in shell arguments. |
| `nerdss-data discover --json replicas` | `groove inspect --json replicas` | The directory tree must contain DATA folders. |
| `groove gui` | `groove studio --qt` | Both keep Qt. Unqualified `groove studio` prefers the installed [Rust workbench](studio.md). Add `--native` to require it. |
| `groove-study --help` | `groove study --help` | The optional driver must be installed. |

Parallel entry points retain their existing syntax, launcher, ABI and
runtime requirements. Use [the MPI guide](../rust/MPI_COMPATIBILITY.md)
for those jobs. Keep using the old names to avoid changes in an existing
workflow. [Verified example](examples/workflow.sh) · [Results](../rust/reports/io05/cli/)

Use [the migration tool](migration-tool.md) to inspect Python files
and notebooks. It does not rewrite simulation command lines. Keep the
original model and saved run for the [result comparison](migration-examples/README.md).
