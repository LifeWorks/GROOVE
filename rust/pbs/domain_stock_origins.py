"""Enter one- and four-owner layouts from the same original explicit plane history."""
import csv
from hashlib import sha256
from pathlib import Path
import re
from zipfile import ZipFile

from domain_assemblies import root, table
from domain_origins import campaign, configure

ARCHIVE = Path("rust/reports/9qo")
INPUTS = ["model.inp", "coords.txt", "pip2.mol", "ap2.mol", "clat.mol", "syn.mol", "alt.mol"]
FORMATS = (("stock", "--import-cpp", "restart.dat"),)


def origins(prefix):
    selection = [r for r in table(ARCHIVE/"seeds.tsv") if r["selected"] == "1"]
    assert len(selection) == 24
    with ZipFile(ARCHIVE/"stock.zip") as z:
        for record in selection:
            seed = record["seed"]
            folder = root/seed
            folder.mkdir()
            for name in INPUTS:
                (folder/name).write_bytes(z.read("input/"+name))
            path = folder/"model.inp"
            text = re.sub(r"(?i)pdbWrite\s*=\s*\d+", "pdbWrite = 1", path.read_text())
            path.write_text(text.replace("start parameters", "start parameters\n    assocDissocWrite = true"))
            configure(folder)
            for t, label in [(1, "first_dat"), (4, "fourth_dat")]:
                source = folder/f"stock-{t}"
                source.mkdir()
                raw = z.read(f"{seed}/restart{t}.dat")
                assert sha256(raw).hexdigest() == record[label]
                (source/"restart.dat").write_bytes(raw)
                for field in ("copy_numbers", "observables"):
                    name = field+"_time.dat"
                    lines = z.read(seed+"/"+name).decode().splitlines()
                    rows = lines[:t+1+int(field == "copy_numbers")]
                    (source/name).write_text("\n".join(rows)+"\n")
                    if field == "copy_numbers":
                        prefix[seed, t] = [state(r) for r in csv.DictReader(rows)]
                frame = z.read(seed+"/trajectory.xyz").decode().splitlines()[t*21:(t+1)*21]
                assert frame[:2] == ["19", f"iteration: {t}"]
                (source/"final_coords.xyz").write_text("\n".join(frame)+"\n")
                yield folder, source, t, 5, FORMATS, ""


def state(row):
    values = [int(row[f"pip2(head~{name})"]) for name in "UPQ"]
    assert sorted(values) == [0, 0, 1]
    return values.index(1)


def inspect(key, start, data):
    seed, cut, mode, part = key
    counts, labels = (list(csv.DictReader(data[k])) for k in ("counts", "observables"))
    assert len(counts) == len(labels) == 11-start
    path = histories[seed, cut] if part == "tail" else prefix[seed, cut]
    history = path[:start]
    for t, (row, obs) in enumerate(zip(counts, labels), start):
        current = state(row)
        assert current >= history[-1]
        if t == start:
            assert current == path[t]
        history.append(current)
        via = 1 in history
        shortcut = current == 2 and not via
        seen = [int(obs[k]) for k in ("pip2P", "otherP", "shortcut")]
        assert seen == [int(via), int(via and current == 2), int(shortcut)]
        out.writerow([*key, t, "UPQ"[current], *seen])
    assert histories.setdefault((seed, cut), history) == history


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    prefix, histories = {}, {}
    with (root/"stock_paths.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow("case cut mode part step state pip2P otherP shortcut".split())
        campaign(origins(prefix), inspect)
