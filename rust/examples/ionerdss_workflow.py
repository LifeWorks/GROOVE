"""Launch a GROOVE example from ioNERDSS 2.2.5 and compare both readers."""
import argparse
from pathlib import Path
import shutil
import subprocess

from ionerdss import Analyzer, Simulation
import numpy as np
import pandas as pd


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--groove", type=Path, required=True, help="Path to the serial groove executable")
    parser.add_argument("--reader", type=Path, required=True, help="Path to nerdss-data with transitions support")
    parser.add_argument("--out", type=Path, required=True, help="New directory for this example")
    options = parser.parse_args()
    groove = options.groove.resolve(strict=True)
    reader = options.reader.resolve(strict=True)
    subprocess.run([reader, "transitions", "--help"], check=True)
    root = options.out.resolve()
    root.mkdir()
    fixture = Path(__file__).resolve().parents[1] / "tests/fixtures/sites/replay"
    # The ioNERDSS driver copies .inp, .mol and .pdb files into each run.
    for source, target in [("model.inp", "parms.inp"), ("A.mol", "A.mol"),
                           ("coords.txt", "fixCoordinates.pdb")]:
        shutil.copyfile(fixture / source, root / target)

    simulation = Simulation(str(root))
    simulation.run_new_simulations(
        nerdss_path=str(groove), sim_indices=[1], coordinate=True, progress=False, verbose=False,
    )
    outputs = root / "nerdss_output"
    data = outputs / "1" / "DATA"
    analyzer = Analyzer(outputs)
    run = analyzer.get_simulation("1")

    # run_new_simulations supplies no seed. Verify against a direct run
    # using the documented GROOVE default, without treating it as a replica.
    direct = root / "direct"
    subprocess.run([groove, "-f", "parms.inp", "-c", "fixCoordinates.pdb",
                    "-s", "1", "--out", direct], cwd=root, check=True)
    for name in ["restart.rsdat", "copy_numbers_time.dat", "histogram_complexes_time.dat",
                 "transition_matrix_time.dat"]:
        if (data / name).read_bytes() != (direct / name).read_bytes():
            raise ValueError(f"Different files for {name}")
    print("PASS launch through Simulation, direct seed 1, checkpoint and three data tables")

    def analyze(command, filename):
        dest = root / f"{command}.csv"
        with dest.open("x") as stream:
            subprocess.run([reader, command, data / filename], check=True, stdout=stream)
        return pd.read_csv(dest, float_precision="round_trip")

    stats = analyze("transitions", "transition_matrix_time.dat")
    expected = analyzer.compute_free_energy(run)
    np.testing.assert_array_equal(stats[["size", "count"]], expected[["size", "count"]])
    np.testing.assert_allclose(stats[["probability", "free_energy"]],
                               expected[["probability", "free_energy"]],
                               rtol=1e-14, atol=0., equal_nan=True)
    lifetime = analyze("lifetimes", "transition_matrix_time.dat")
    for size in stats["size"]:
        np.testing.assert_array_equal(lifetime.loc[lifetime["size"] == size, "lifetime_s"],
                                      run.get_lifetimes(size))
    sizes = analyze("sizes", "histogram_complexes_time.dat")
    times, largest = run.get_largest_size_time_series()
    np.testing.assert_array_equal(sizes["Time (s)"], times)
    np.testing.assert_array_equal(sizes["largest_size"], largest)
    np.testing.assert_allclose(sizes["mass_weighted_average"], run.get_average_size_time_series()[1],
                               rtol=1e-14, atol=0., equal_nan=True)
    print(f"PASS Analyzer and native reader: {len(stats)} sizes, {len(lifetime)} lifetimes, "
          f"{len(sizes)} histogram frames")
    print(f"Results in {root}")


if __name__ == "__main__":
    main()
