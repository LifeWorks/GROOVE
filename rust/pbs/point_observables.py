"""Compare counts for shared and distinct reversible point observables."""
import csv
from itertools import product
from pathlib import Path
import shutil
import subprocess
from site_switch import cpp, rust, root, exchange

fixture = Path("rust/tests/fixtures/fiber/competition")


def run(case, seed, release):
    folder = root / f"{case}-{seed}-{release}"
    folder.mkdir()
    for file in fixture.glob("*.mol"):
        shutil.copy(file, folder)
    text = (fixture/"transfer.inp").read_text().replace("offRatekb = 10000000", "offRatekb = " + release)
    text = text.replace("R(r!1).B(b!1)", "R(r!1).B(b!1)\n    observeLabel = right")
    if case != "single":
        second = "right" if case == "shared" else "left"
        text = text.replace("A(a!1).B(b!1)", "A(a!1).B(b!1)\n    observeLabel = " + second)
    (folder/"model.inp").write_text(text)
    shutil.copy(fixture/"transfer.txt", folder/"coords")
    args = ["-f","model.inp","-c","coords","-s",str(seed)]
    for name, cmd in (("cpp", [cpp,*args]), ("rust", [rust,*args,"--serial-neighbors","--out","rs"])):
        with (folder/(name+".log")).open("w") as log:
            subprocess.run(cmd,cwd=folder,check=True,stdout=log,stderr=log,timeout=45)
    split = exchange(folder,seed,("-c","coords"),("--serial-neighbors",))

    def rows(where):
        path = folder/where/"observables_time.dat"
        if not path.is_file():
            return []
        with path.open() as f:
            return list(csv.reader(f))

    native = rows("rs")
    with (folder/"rs/copy_numbers_time.dat").open() as f:
        _, *counts = csv.reader(f)
    skip = int(case == "distinct")
    expected = [["Time (s)", "left", "right"] if skip else ["Time (s)", "right"]]
    for r in counts[skip:]:
        right,left = r[-2:]
        values = [left,right] if skip else [str(int(left)+int(right))] if case == "shared" else [right]
        expected.append([r[0], *values])
    assert native == expected
    def same(where, first):
        actual = rows(where)
        wanted = [native[0],*native[1+max(0,first-skip):]]
        if where == "back/DATA":
            # Serial continuation appends after the restart frame without a header.
            wanted = wanted[2:]
        return int(actual == wanted or actual == wanted + [wanted[-1]])
    return [sum(sum(map(int,r[1:])) for r in native[1:]),*split,
            same("DATA",0),same("native",3),same("import",3),same("back/DATA",3)]


with (root/"point_observables.tsv").open("w") as f:
    writer = csv.writer(f,delimiter="\t",lineterminator="\n")
    writer.writerow("labels seed off occupied native from_cpp to_cpp fresh_obs native_obs import_obs return_obs".split())
    passed = 0
    for key in product(("single","shared","distinct"),(1,17,123,832),("0","1e7")):
        row = run(*key)
        writer.writerow([*key,*row])
        print(*key,*row)
        f.flush()
        passed += all(r == 1 for r in row[1:])
    assert passed == 24, passed
