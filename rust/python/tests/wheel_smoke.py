"""Strict, local-wheel smoke test for one interpreter on the named native host."""
from argparse import ArgumentParser
import csv
from email.parser import BytesParser
import gzip
import hashlib
import importlib.metadata as metadata
from importlib.util import find_spec
import json
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import sysconfig
import tempfile
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[3]
VERSION = "1.0.0"


def validate_environment(wheel, expected):
    import groove
    names = {
        "__version__", "ModelProject", "SystemRecords", "System", "check_model", "discover",
        "analyze", "Analyzer", "Simulation", "DataLoader", "Trajectory", "load_system",
        "SimulationData", "SimulationMetadata", "LegacyPlotInterface", "system_from_dict",
        "ensemble", "platonic_solid_generator", "build_system_from_plat", "convert_simularium",
        "ODEPipelineConfig", "run_ode_pipeline", "build_system_from_pdb",
        "prepare_structure_validation_for_system", "compare_structure_to_design",
        "StructureValidationConfig", "StructureValidationArtifacts", "StructureAlignmentResult",
        "visualize_trajectory_ovito", "render_trajectory_movie",
    }
    assert names <= set(dir(groove)) and names <= set(groove.__all__)
    assert groove.__version__ == VERSION == metadata.version("groove-nerdss")
    assert Path(groove.__file__).resolve().is_relative_to(Path(sys.prefix).resolve())
    assert find_spec("ionerdss") is None and "ionerdss" not in sys.modules
    assert sys.prefix != sys.base_prefix and sys.implementation.name == "cpython"
    assert not sysconfig.get_config_var("Py_GIL_DISABLED")
    assert sys.version_info >= (3, 10)
    machine = platform.machine().lower()
    cpu = {"amd64": "x86_64", "aarch64": "arm64"}.get(machine, machine)
    system = platform.system().lower()
    assert expected == f"{system}-{cpu}", (expected, system, machine)
    with ZipFile(wheel) as handle:
        def get(suffix):
            matches = [n for n in handle.namelist() if n.endswith(suffix)]
            assert len(matches) == 1, (suffix, matches)
            return handle.read(matches[0])

        dist = BytesParser().parsebytes(get(".dist-info/METADATA"))
        assert dist["Name"] == "groove-nerdss" and dist["Version"] == VERSION
        assert dist["Requires-Python"] == ">=3.10"
        assert all("extra ==" in req for req in dist.get_all("Requires-Dist", []))
        assert {"full", "compat", "movie", "desktop", "analysis", "notebook", "plots",
                "simularium"} <= set(dist.get_all("Provides-Extra", []))
        assert get("groove/_tk.py") == (ROOT / "gui.py").read_bytes()
        assert b"GNU GENERAL PUBLIC LICENSE" in get(".dist-info/licenses/LICENSE")
        assert "groove/py.typed" in handle.namelist()
        tags = BytesParser().parsebytes(get(".dist-info/WHEEL")).get_all("Tag")
        name = f"groove_nerdss-{VERSION}-cp310-abi3-"
        assert wheel.name.startswith(name) and wheel.suffix == ".whl"
        platforms = wheel.stem[len(name):].split(".")
        assert set(tags) == {"cp310-abi3-" + p for p in platforms}
        pattern = {"linux": r"(?:manylinux_\d+_\d+|manylinux2014|linux)_" +
                   ("aarch64" if cpu == "arm64" else cpu),
                   "darwin": r"macosx_\d+_\d+_" + cpu, "windows": "win_amd64"}[system]
        assert all(re.fullmatch(pattern, p) for p in platforms), platforms
        suffix = ".pyd" if system == "windows" else ".so"
        assert any(n.startswith("groove/_native") and n.endswith(suffix) for n in handle.namelist())
    samples = ROOT / "rust/tests/fixtures"
    with tempfile.TemporaryDirectory() as folder:
        project = Path(folder) / "project with spaces"
        data = project / "one" / "DATA"
        data.mkdir(parents=True)
        for item in (samples / "sites/replay").iterdir():
            if item.name in ("model.inp", "A.mol"):
                shutil.copyfile(item, project / item.name)
        for item in (samples / "io05/one/DATA").glob("*.gz"):
            (data / item.stem).write_bytes(gzip.decompress(item.read_bytes()))
        assert groove.discover(project) == [(data.parent, "one", "one")]
        table = data / "copy_numbers_time.dat"
        counts = list(csv.DictReader(groove.analyze(["counts", str(table)]).splitlines()))
        assert [int(c["A(c)"]) for c in counts] == [3, 2, 3, 2, 3]
        snapshot = groove.ModelProject(project / "model.inp")
        snapshot.save(project / "copy.json")
        restored = groove.ModelProject.open(project / "copy.json").edit("nItr", "6")
        assert groove.check_model(restored.export(project / "restored model")) == 5
        assert restored.geometry[0]["sites"][1]["name"] == "q"
        assert groove.System is groove.SystemRecords
        assert groove.System("empty").get_summary()["molecule_instances_count"] == 0
        ws = groove.Simulation(project)
        ws.parmfile = "model.inp"
        assert groove.check_model(project / ws.parmfile) == 4
        assert ws.pull_parameter_file_information(ws.parmfile)["WaterBox"] == [60., 60., 60.]
        ws.modify_inp_file({"nItr": 6}, output="longer.inp")
        assert groove.check_model(project / "longer.inp") == 5
        assert groove.check_model(project / ws.parmfile) == 4
        try:
            groove.analyze(["counts", str(project / "absent.dat")])
        except ValueError as exc:
            assert "absent.dat" in str(exc)
        else:
            raise AssertionError("missing file accepted")
        try:
            groove.Analyzer
        except ImportError as exc:
            assert "analysis extra" in str(exc)
        else:
            raise AssertionError("base should have no analysis packages")
        example = json.loads((ROOT / "docs/examples/analysis.ipynb").read_text(encoding="utf-8"))
        assert len([c for c in example["cells"] if c["cell_type"] == "code"]) == 5
        assert "ionerdss" not in sys.modules
    print(json.dumps(dict(wheel=wheel.name, sha256=hashlib.sha256(wheel.read_bytes()).hexdigest(),
                          host=expected, interpreter=platform.python_version(), os=platform.platform(),
                          tags=tags, passed=True), sort_keys=True))


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("wheel", type=Path)
    parser.add_argument("host", choices=["linux-x86_64", "linux-arm64", "darwin-arm64",
                                         "darwin-x86_64", "windows-x86_64"])
    parser.add_argument("--installed", action="store_true")
    args = parser.parse_args()
    wheel = args.wheel.absolute()
    if args.installed:
        validate_environment(wheel, args.host)
        return
    with tempfile.TemporaryDirectory() as path:
        prefix = Path(path) / "fresh prefix"
        subprocess.run([sys.executable, "-IB", ROOT / "rust/python/install.py", wheel, prefix], check=True)
        interpreter = prefix / ("Scripts/python.exe" if sys.platform == "win32" else "bin/python")
        subprocess.run([interpreter, "-IB", Path(__file__).absolute(), wheel, args.host, "--installed"],
                       check=True)


if __name__ == "__main__":
    main()
