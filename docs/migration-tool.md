# Review and convert an ioNERDSS project

[Migration guide](migrating-from-ionerdss.md) · [Example](migration-examples/) · [API mapping](../rust/IONERDSS_API_MAPPING.tsv) · [Validation](../rust/MIGRATION_TOOL_REPORT.md)

Use GROOVE with the base wheel installed in the interpreter selected
by `GROOVE_PYTHON`. The separate Python entry point is useful on machines
without the serial executable. Run from a trusted directory with target
paths as arguments. Neither entry point executes a target script or kernel.

## Start with a report

From a checkout in Bash or Fish, run the following commands. Choose a new
destination each time you request a copy.

```sh
groove migrate --help
groove migrate inspect docs/migration-examples
groove migrate report docs/migration-examples --json
groove migrate convert docs/migration-examples --out ../migrated-study
groove migrate check ../migrated-study
```

The shorter form `groove migrate PATH` also inspects. With the wheel
alone, run the equivalent read-only command in a terminal or PowerShell.

```text
python -IB -m groove migrate inspect docs/migration-examples --json
```

`check` exits unsuccessfully if any proposed edit, unsupported import or
review item remains. A clean check says only that no tracked source event
remains. Compare actual analyses before switching environments. A report
contains per-file changes, events, one-based line and cell numbers, warning
codes, inferred profiles and a suggested local wheel requirement. `changed`
counts files. `counts` counts events. Only `convert` with `--out` writes
anything. It refuses existing destinations and nested project outputs.

| Event | Meaning | What to do |
|---|---|---|
| auto | Known import or dependency field | Review the proposed copy |
| compat | Known name still requires the pinned provider | Keep the relevant extra |
| manual | Variable lookup, interactive syntax or uncertain context | Review location and profile |
| unsupported | Missing import mapping or other language | Keep the original environment for that portion |

## What a copy contains

Select a `.py` file, `.ipynb` file, `requirements*.txt`, `pyproject.toml`
or a project. A project copy includes only these source and manifest files.
It skips links, standard virtual environments, build trees and Notebook
checkpoint directories. Keep models, libraries, results and unrelated files
in your own project copy. It does not move data or change working directories.

The parser uses syntax locations. An import like `import ionerdss as ion`
keeps the alias. Plain `import ionerdss` can become `import groove as ionerdss`,
so existing variable references continue to work. Ambiguous bindings, stars,
unmapped deep modules and mixed unsupported names stay in place. Resolve
dynamic imports and nonstandard cells manually. A converted notebook retains
cell order, Markdown, IDs, metadata, counts and existing output. Those outputs
still describe the original execution. JSON indentation can change.

Plain or `==2.2.5` requirements can be converted to a versioned local wheel
requirement. Use `--profile` for a standalone manifest. Review any additional
packages the script loads dynamically. TOML conversion requires Python 3.11
or newer. The tool checks the parsed PEP 621 fields and leaves ambiguous
declarations, other pins, URLs and existing GROOVE dependencies unchanged.
It never contacts a package index. Use the [installation guide](python-installation.md)
to supply the corresponding trusted wheel and optional dependencies.

## Before trusting results

Check units, transition labels, time schedules, paths, missing-run behavior,
random streams, restart formats and JSON round-trips. Keep the previous
environment until the comparison is complete. The tool never edits these
scientific inputs. One migration report cannot infer the behavior of code
assembled dynamically or of a custom widget. See the
[worked example](migration-examples/).
