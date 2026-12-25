# Catalytic release during soluble rigid turnover

Solver `f8db315` adds release-coupled switches to single-template
creation and loss. A just-released dimer can now have a P endpoint
where the binding rule required U. To restore its contact, follow each
product through the rate prefix and match a possible release outcome
before looking for an earlier binding rate. The free-body sink can
remove that member on the next step.

The [protocol](protocol.md) covers 72 starts per geometry. The box
uses the same Rust starts twice. It produced 621 births, 156 removals
and 333 switches. The sphere produced 372 births, 120 removals and
168 switches. Each of the 144 distinct starts passed at steps 2 and 3
both natively and when Rust read its serial export. The serial results
below require agreement on copy numbers, final printed coordinates and
the random stream. Fresh runs also compare species names.

| Reference | Fresh | C++ import at 2 / 3 | RX1 needed at 2 / 3 | C++ return at 2 / 3 |
|---|---:|---:|---:|---:|
| [335847 box 316507](standard.tsv) | 24/72 | 24 / 24 | 48 / 48 | 24 / 24 |
| [335848 box 317429](diagnostic.tsv) | 54/72 | 48 / 30 | 24 / 42 | 66 / 68 |
| [335849 sphere 311745](sphere.tsv) | 18/24 | 18 / 18 | 0 / 0 | 24 / 24 |

The 48 spherical cases with sinks are native and RX1 controls only
([#232](https://github.com/LifeWorks/GROOVE/issues/232)). The second
box executable contains the [9ee](../9ee/README.md) changes for
#105 and #106. Keep the results from both executables. The 18
diagnostic fresh differences all include both birth and loss.
Six change counts at step 6 after the first RNG difference at 5.
The final printed coordinates differ in all 18. See
[#164](https://github.com/LifeWorks/GROOVE/issues/164) for earlier
evidence about vacancy reuse. A rejected untagged import remains a
separate outcome from a different numerical suffix.

[Raw checkpoints](serial-cuts.zip) show two mechanisms separately.
For the spherical two-site source with seed 123 and a c switch, the
step-1 bond touches c on member 1. The older executable instead sets
c on member 0 to P at step 2 ([#88](https://github.com/LifeWorks/GROOVE/issues/88)).
Totals first differ at 3. For the two-site mixed box run, RX1 is present
in the exported input but absent in the next C++ files. All ten
diagnostic return differences use two-site templates. See
[#287](https://github.com/LifeWorks/GROOVE/issues/287) and the
[paired follow-up](../9iz/protocol.md).

The initial reader mistook the iteration for a count
([#286](https://github.com/LifeWorks/GROOVE/issues/286)). Keep the
[335844 header](335844.header.txt) with its [count table](335844.counts.txt)
and the [335846 header](335846.header.txt) with its [count table](335846.counts.txt).
335844–335846 stopped before the serial comparison. Driver `6cdc8f0`
repeated the original inputs. 335841 and 335842 passed 774 serial and
665 overlapping functional checks. See [jobs](queue.tsv), [receipts](receipts.tsv),
[summary](summary.tsv), [review](check.py) and
[commands](../../TESTING.md#catalysis-during-rigid-turnover).
