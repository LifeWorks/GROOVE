"""Check files made by the GUI against direct serial simulation and joined tables."""
import csv
import json
from pathlib import Path
import subprocess
import sys


def receipt(path, state="completed"):
    data = json.loads((path / "run.json").read_text())
    assert data["status"] == state and (path / "output.log").exists(), data
    assert (path / "output.log").is_file()
    return data


def runs():
    root = Path("example")
    first = root / "runs-001/1"
    next_run = first / "part-001"
    replicas = [root / "runs-002" / i for i in ("1", "2")]
    assert receipt(first)["seed"] == 123
    restarted = receipt(next_run)
    assert restarted["initial_seed"] == 123 and restarted["seed"] is None
    assert restarted["stream"] == "native_checkpoint" and "-s" not in restarted["command"]
    assert [receipt(p)["seed"] for p in replicas] == [123, 124]
    auto = [receipt(root / "runs-004" / i) for i in ("1", "2")]
    assert len({r["effective_seed"] for r in auto}) == 2 and all(r["seed"] for r in auto)
    # Close-contact replay coordinates are valid for specified streams only.
    # Automatic seeds use the same deck with solver-selected initial placement.
    for i, r in enumerate(auto, 1):
        assert "-c" not in r["command"]
        dest = Path(f"direct-auto-{i}").resolve()
        subprocess.run([Path("bin/groove").resolve(), "-f", "model-edited.inp", "-s",
                        str(r["seed"]), "--out", dest], cwd=root, check=True)
        for name in ("restart.rsdat", "copy_numbers_time.dat", "transition_matrix_time.dat",
                     "histogram_complexes_time.dat", "observables_time.dat"):
            assert (root/"runs-004"/str(i)/"DATA"/name).read_bytes() == (dest/name).read_bytes(), name
    print("PASS two recorded automatic seeds and exact CLI replay", *(r["seed"] for r in auto))
    assert receipt(root / "runs-005/1", "failed")["exit"] != 0
    assert receipt(Path("long/runs-001/1"), "cancelled")["error"] == "cancelled by user"
    assert receipt(Path("long/runs-002/1"))["exit"] == 0
    assert receipt(root / "runs-003/1")["seed"] == 123
    assert not (root / "runs-001/2").exists()
    print("PASS one start per request, retained failure, user stop and successful subsequent run")
    for path, seeds in [(root / "run-records.csv", [123]), (root / "run-records-1.csv", [123, 124])]:
        with path.open() as stream:
            rows = list(csv.DictReader(stream))
        assert [int(r["initial_seed"]) for r in rows] == seeds
        assert all(json.loads(r["command"])[0].endswith("groove") for r in rows)
    print("PASS exported seeds and argument vectors")
    exe = Path("bin/groove").resolve()
    data = Path("bin/nerdss-data").resolve()
    for seed, actual in zip((123, 124), replicas):
        out = Path("direct-" + str(seed)).resolve()
        subprocess.run([exe, "-f", "model-edited.inp", "-s", str(seed), "-c", "coords.txt",
                        "--out", out], cwd=root, check=True)
        for name in ("restart.rsdat", "copy_numbers_time.dat", "transition_matrix_time.dat",
                     "histogram_complexes_time.dat", "observables_time.dat"):
            ref = (out / name).read_bytes()
            assert (actual / "DATA" / name).read_bytes() == ref, (seed, name)
            if seed == 123:
                assert (root / "runs-003/1/DATA" / name).read_bytes() == ref, name
                if name == "restart.rsdat":
                    assert (next_run/"DATA"/name).read_bytes() == ref
                if name in ("copy_numbers_time.dat", "histogram_complexes_time.dat", "observables_time.dat"):
                    mode = {"copy_numbers_time.dat": "counts", "histogram_complexes_time.dat": "histogram",
                            "observables_time.dat": "observables"}[name]
                    joined = subprocess.check_output([data, "join", mode, first/"DATA"/name, next_run/"DATA"/name])
                    assert joined == ref, name
                    assert (first/"joined-001/DATA"/name).read_bytes() == ref, name
                    Path("joined-" + name).write_bytes(joined)
        print("PASS identical GUI/CLI tables and native checkpoint", seed)
    provenance = json.loads((first / "joined-001/studio-history.json").read_text())
    assert [p["segment"] for p in provenance["segments"]] == ["1", "part-001"]
    # Check the rendered data for the short first segment and the full joined trace.
    import xml.etree.ElementTree as ET
    for folder, source, keep in [("export-001",first,2),("export-002",first/"joined-001",4)]:
        exported = root / folder
        info = json.loads((exported/"provenance.json").read_text())
        assert Path(info["inputs"][0]).samefile(source/"DATA/copy_numbers_time.dat")
        assert info["horizontal_scale"]==1e6 and info["horizontal"]=="Time (µs)"
        expected = list(csv.reader((source/"DATA/copy_numbers_time.dat").read_text().splitlines()))
        rows = list(csv.reader((exported/"counts.csv").read_text().splitlines()))
        assert rows[0] == expected[0][:keep]
        assert [[float(x) for x in row] for row in rows[1:]] == [[float(x) for x in row[:keep]] for row in expected[1:]]
        assert len(rows)-1 == info["rows"]
        svg = ET.parse(exported/"counts.svg")
        lines = svg.findall(".//{*}g[@data-series]")
        assert [g.attrib["data-series"] for g in lines]==rows[0][1:]
        for k, g in enumerate(lines, 1):
            coords = [(float(e.get("data-x")),float(e.get("data-y"))) for e in g.findall("{*}circle")]
            assert coords == [(float(row[0]),float(row[k])) for row in rows[1:]]
        assert (exported/"counts.png").read_bytes()[:8]==b"\x89PNG\r\n\x1a\n"
        print("PASS segment and figure",folder,info["rows"],rows[0])
    print("PASS GUI merge with two receipts, counts, observables and histogram")
    print("PASS replica 1 replay and two-segment continuation at absolute 2 then 6")


if __name__ == "__main__":
    runs()
