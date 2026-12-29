# Saved-run analysis and figure verification

[External events](events) · [Timestamped interaction](interaction.txt) ·
[First pass and failure](../jobs/378759.log.txt) · [Recheck](../jobs/378762.log.txt)

PBS 378759 (ab1e4888) opened unmodified results from [PBS 378742](../run/README.md).
This development build still carried the baseline manifest version.
XTest drove the real native window in an isolated application environment.
The independent verifier uses Python, the command-line reader and a PNG decoder.
The original inputs are in [replica 1](replica-1) and [replica 2](replica-2).
Files with significant trailing spaces use lossless gzip here.

| Operation | Recorded files | Check |
|---|---|---|
| [Select a run](results.png) and compare [two replicas](statistics.png) | [Table](export-001/ensemble.csv), [SVG](export-001/ensemble.svg), [PNG](export-001/ensemble.png), [method](export-001/provenance.json) | 7 samples, n = 2. Counts 2 and 3 at 0.3 µs give mean 2.5, sample SD 0.7071067811865476 and SEM 0.5. The user switched the [SD band](ensemble.png) to [SEM](sem.png) before [export](export.png). |
| Sum two columns | [Sum](export-002/sum.csv) | Row by row integer addition |
| Read an observable | [Observables](export-003/observables.csv) | Matches the input time and signed value |
| Count complex compositions | [Composition](export-004/composition.csv) | Whole complexes from each independent histogram entry |
| Largest and mass-weighted size | [Sizes](export-005/sizes.csv) | Same numeric values as the CLI and direct size calculation |
| Frame 2 | [Size histogram](distribution.png) and [data](export-006/distribution.csv) | One monomer and one dimer at 0.3 µs |
| Tracked type A | [Matrix](transition.png), [20 destination rows](export-007/transitions.csv), [9 lifetimes](export-008/lifetimes.csv) | Same values as `nerdss-data transitions --matrix` and `lifetimes` |
| [Applied interval](interval.png) and [rejected log transform](log-error.png) | [4 selected samples](export-009/counts.csv), [all 7 samples](export-010/counts.csv) | Inclusive 0.3–1.2 µs, seconds in the CSV. Zero points retained. |

## Diagnostic history

[#694](https://github.com/LifeWorks/GROOVE/issues/694) concerns the verifier.
PBS 378759 completed all ten exports. The check equated free c sites with
isolated molecules. A dimer in this example contributes one free c site and
one free q site. At 0.3 µs, one monomer plus one dimer gives **two** of
each free site on **three** molecules. Fix 4ccf5c32 reads whole complexes
and independently checks both site counts, total subunits and bond count
in every frame. PBS 378762 verified the original input and all ten unchanged
exports. Neither the samples nor the desktop changed.

The [checker](../../../pbs/native_plots.py) reads the PNG pixels at the
topmost series, decodes the SVG geometry and checks the scale, labels,
bands, line styles and range. Scientific values match exactly after parsing.
The 0.001 logical pixel allowance applies only to drawn coordinates after
the single-precision display transform and text serialization.
