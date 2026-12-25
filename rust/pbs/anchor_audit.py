"""Check every displacement bin of a saved site assembly before continuing."""
import csv
from math import dist
from explicit_rates import root, rust, invoke, rows, outputs, compare


def restart(path):
    text = path.read_bytes().splitlines()
    i, = [i for i, line in enumerate(text) if line.startswith(b"#counterArrays.NLoops")]
    loops, partner, system, plane, bulk, mixed, span, success, size = map(int, text[i+1].split())
    assert size == 20
    return [loops, partner, system, span, plane, bulk, mixed, success]


def counters(folder, i):
    lines = (folder/"bound_pair_time.dat").read_text().splitlines()
    assert lines[0].split()[-8:] == ("Nloops nOverlapPartner nOverlapSystem nOverlapSpanBox "
                                   "nDisplace2D nDisplace3D nDisplace3Dto2D nAssocSuccess").split()
    return list(map(int, lines[i+1].split()[-8:]))


def frames(folder):
    lines = (folder/outputs[2]).read_text().splitlines()
    if folder.name == "DATA":
        assert len(lines) == 216 and lines[-16:] == lines[-34:-18]
        lines = lines[:-18]
    assert len(lines) == 198
    result = []
    for i in range(0, len(lines), 18):
        assert int(lines[i]) == 16
        result.append([[float(x) for x in row.split()[1:]] for row in lines[i+2:i+18]])
    return result


def gaps(xyz, values):
    assert len(xyz) == 16
    side = int(values["ap2(sy)"]) and int(values["syn(ap)"])
    return [f"{dist(xyz[i], xyz[j]):.9f}" for i, j in ((1,15), (1,3), (5,14))]+[
            int(side), int(values["pip2(head~U)"]), int(values["pip2(head~P)"])]


def audit(row, track):
    key = [row[k] for k in ("order", "seed", "target")]
    folder = root/"-".join(key)
    paths = [folder/"DATA", folder/"full"]
    coords = list(map(frames, paths))
    counts = [rows(p, outputs[0]) for p in paths]
    for t in range(11):
        pairs = []
        for p, xyz, data in zip(paths, coords, counts):
            pairs.extend(gaps(xyz[t], dict(zip(data[0], data[t+1]))))
            pairs.extend(counters(p, t)[4:7])
        track.writerow([*key, t, int(coords[0][t] == coords[1][t]), *pairs])
    stock, native = restart(folder/"RESTARTS/restart2.dat"), restart(folder/"cut/restart.dat")
    assert counters(paths[0], 2) == stock
    assert counters(paths[1], 2) == counters(folder/"direct", 0) == native
    assert counters(folder/"self", 0) == native
    status = row["incoming"]
    if status.startswith("exit-"):
        assert "invalid anchored site" in (folder/"stock.log").read_text()
        return [*key, *stock, *native, status, "-", "-"]
    assert counters(folder/"stock", 0) == stock
    cmd = [rust, "-f", "model.inp", "--serial-neighbors", "--export-cpp", "--until", "2"]
    args = ["--import-cpp", "RESTARTS/restart2.dat", "--cpp-rng", "RESTARTS/rng_state2"]
    assert not invoke(folder, "save", cmd+args+["--out", "save"]), key
    saved = folder/"save"
    assert restart(saved/"restart.dat") == counters(saved, 0) == stock
    layout = (saved/"restart.rsdat").read_text().splitlines()[0].split()[1]
    assert (layout == "51") == bool(stock[4] or stock[6])
    assert not invoke(folder, "again", cmd+["-r", "save/restart.rsdat", "--out", "again"]), key
    again = folder/"again"
    assert restart(again/"restart.dat") == counters(again, 0) == stock
    assert compare(saved, again, ("restart.rsdat", "rng_state", "bound_pair_time.dat")) == "ok"
    return [*key, *stock, *native, status, layout, "ok"]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"anchors.tsv").open() as f, (root/"counters.tsv").open("w") as g, (root/"gaps.tsv").open("w") as h:
        result = csv.writer(g, delimiter="\t", lineterminator="\n")
        track = csv.writer(h, delimiter="\t", lineterminator="\n")
        keys = ["order", "seed", "target"]

        def both(names):
            return [tag+"_"+name for tag in ("cpp", "rust") for name in names.split()]

        result.writerow(keys+both("loops partner system span plane bulk mixed success")+["incoming", "layout", "saved"])
        track.writerow(keys+["step", "identical"]+both("pi head side free U P plane bulk mixed"))
        records = list(csv.DictReader(f, delimiter="\t"))
        assert len(records) == 54
        for record in records:
            result.writerow(audit(record, track))
            g.flush()
            h.flush()
