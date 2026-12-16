# Downstream compatibility

Keep the original consumers available during migration. The serial Rust runner writes to the new directory supplied with `--out`. The Rust MPI runner writes the same files and can add [rank tables and CIF files](mpi/README.md#partitioned-output). Use the native checkpoint for Rust continuations.

## Inventory at the C++ baseline

| Component | File contract and current scope |
| --- | --- |
| `python_scripts/plot_copy_numbers_time.py` | Sums column 1 of four hard-coded rank CSV files by time. Rank mode places these files under `DATA`. For repeated rounded times, preserve row order when combining ranks. |
| `python_scripts/mergePDB.py`, `plotPDB.py` | Assume four rank-prefixed PDBs and `PDB/mergePDB`. The current C++ MPI writer emits CIF. Standard Rust PDB files are already global. |
| `helper_scripts/pull_complex*.py`, `pull_1col.py`, `pull_2col.py`, `clat_*.py` | Use fixed species names, fixed column positions or historical iteration headers. The native histogram records time in seconds and a row for each nonempty composition. |
| `helper_scripts/write_pdb_from_xyz.py` | Converts XYZ with fixed site multiplicity, a literal space separator and three placeholder atoms. Native XYZ uses padded fields and can contain mixed site counts. For new simulations use the simulator's PDB writer. |
| `helper_scripts/concatenate_files.py`, `combine_MABMruns.bsh` | Join selected historical output tables. Consecutive native restart segments both include the shared endpoint. Appending segments and summing simultaneous rank counts require different operations. |
| `helper_scripts/get_crds_complex.py`, `remove_*.py`, `gen_delete_*.bsh` | Edit fragments of C++ restart data, renumber records and change inputs. Do not apply them to `restart.rsdat`. The serial C++ bridge is limited to the models documented in the [runner guide](README.md). |
| `helper_scripts/clean_push.bsh`, `text_search.bsh` | Repository housekeeping and text search. Outside the simulation file formats. |
| `gui.py` | Generates parameter and molecule files. Run validation on exported models before starting a trajectory. |
| `MATLAB_functions` | Seven coordinate, rotation, time-step and plotting routines. No direct runtime file reader was identified. |
| Nine tracked notebooks | The bimolecular and flat assembly notebooks name the global count file. The trimer and ODE examples read the histogram. Other notebooks include commands, analysis and input generation. The inventory examines code cells only. |

The inventory does not establish end-to-end GUI, notebook or MATLAB compatibility. The original scripts have not been changed.
