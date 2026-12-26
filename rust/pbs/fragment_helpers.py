"""Check the standalone fragment extractor and the archived six-line helper workflow."""
import ast
import re
import subprocess
import sys
from pathlib import Path

root = Path.cwd().parent
helpers = Path.cwd() / "helper_scripts"
fixture = Path.cwd() / "rust/tests/fixtures/flat_free/states-5.txt"


def run(folder, script, *args):
    with (folder / (script.name + ".log")).open("w") as log:
        subprocess.run([sys.executable, "-B", script, *args], stdout=log, stderr=log,
                       cwd=folder, timeout=20, check=True)


def main(out):
    def record(*values):
        print(*values, sep="\t", file=out, flush=True)

    record("program", "test", "original", "corrected", "expected")
    old = root / "helper_scripts"
    # Change syntax only in the disposable control to isolate the two file errors.
    for name in sorted([*old.glob("remove_*.py"), old / "get_crds_complex.py"]):
        source = name.read_text()
        try:
            ast.parse(source)
        except SyntaxError as error:
            record(name.name, "python3", error.lineno, "accepted", "accepted")
        else:
            raise AssertionError(name)
        translated = re.sub(r'(?m)^([ \t]*)print +(["\'][^\n]+)$',
                            lambda m: m[1] + "print(" + m[2].rstrip() + ")", source)
        name.write_text(translated)
        ast.parse((helpers / name.name).read_text())

    original, fixed = [], []
    raw = fixture.read_text().splitlines(keepends=True)
    mol = raw.index("#All Molecules and coordinates\n")
    comp = raw.index("#All Complexes and their components\n")
    obs = raw.index("#Observables\n")
    for path, results in [(old, original), (helpers, fixed)]:
        folder = root / ("before" if path == old else "after")
        folder.mkdir()
        run(folder, path / "get_crds_complex.py", fixture)
        assert (folder / "crds.inp").read_text() == "".join(raw[mol + 2:comp])
        assert (folder / "complex1.inp").read_text() == "".join(raw[comp + 2:obs])
        rows = (folder / "complex.inp").read_text().splitlines(keepends=True)
        results.append(len(rows))
        if path == helpers:
            assert rows == raw[comp + 2:obs - 1]
        for first, second in (("remove_empty1", "remove_empty2"),
                              ("remove_molecules_step1", "remove_molecules_4inputs")):
            sub = folder / first
            sub.mkdir()
            # Historical layout. Keep the final nonzero separation distinct
            # from the following zero-length list of vacant particle slots.
            (sub / "crds.inp").write_text("".join(
                f"{i} 0 {i} 0 0\n1.000000000000 1 0 0\n{i} 0 0\n1 0\n0\n0\n1\n"
                f"1 0 0 1 P 0\n{i} 0 0\n1 {1-i}\n1 0\n1 0\n1 1\n1 0.1\n1 2.5\n"
                for i in range(2)) + "0\n")
            (sub / "complex.inp").write_text("".join(
                f"{i} 0 1 1\n{i} 0 0\n1 1 0\n0 0 1\n1 {i}\n1 1\n" for i in range(2)))
            args = ["crds.inp", "complex.inp"]
            run(sub, path / (first + ".py"), *args)
            maps = ["Original_ReducedMolecule.dat", "Original_thenReducedComplex.dat"]
            for name in maps:
                assert (sub / name).read_text().split() == ["0", "0", "1", "1"]
            run(sub, path / (second + ".py"), *args, *maps)
            output = (sub / "UPDATED_RENUM_cleancrds.dat").read_text().splitlines()
            stop = next(i for i, row in enumerate(output) if row.startswith("#All Complexes"))
            results.append(output[stop - 1].strip())

    for name, a, b, expected in zip(["get_crds_complex", "remove_empty2", "remove_molecules_4inputs"],
                                     original, fixed, [108, "0", "0"]):
        record(name, "complex-lines" if isinstance(b, int) else "vacant-slots", a, b, expected)
        assert a != expected and b == expected


if __name__ == "__main__":
    with (root / "fragments.tsv").open("w") as report:
        main(report)
