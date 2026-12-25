"""Change the three rates independently with immediate and repeated returns."""
import csv
import os
import sys

from point_release_reference import cases, declarations, prepare
from point_contact_exchange import RUN, digest, incoming, run
from point_mixed_exchange import frame

files = ("restart.rsdat", "restart.dat", "rng_state")
stages = ("quiet", "accelerate", "last")
layout = (("base", 1, 0), ("now", 1, 1), ("advance", 3, 1), ("fast", 6, 2),
          ("finish", 10, 3), ("return", 10, 3))


def make(folder, direction, order, scene, shared, held=False):
    prepare(folder, direction, order, scene)
    text = (folder/"parms.inp").read_text()
    if held:
        # Start with a captured A+B. A tiny independent off rate keeps
        # that bond while the release-triggered branch is disabled.
        text = text.replace("onRate3Dka = 988.19", "onRate3Dka = 1e10").replace(
            "offRatekb = 1e6", "offRatekb = 1e-8")
    if shared:
        for name in ("hits", "edits", "bound"):
            text = text.replace("observeLabel = "+name, "observeLabel = all")
    (folder/"parms.inp").write_text(text)
    row = {key: value.splitlines()[0].strip() for key, value in declarations(direction).items()}
    reverse = "" if direction == "one" else "\noffRatekb=0"
    active = "" if direction == "one" else "\noffRatekb=1000000"
    pairs = (f"{row['b']}\nkcat=0\n{row['c']}\nonRate3Dka=242.41{reverse}",
             f"{row['f']}\nrate=1e6\n{row['c']}\nonRate3Dka=2e7{active}\n"
             f"{row['b']}\nonRate3Dka=1e9\noffRatekb=0\nkcat=1e10",
             f"{row['b']}\nkcat=1e7\n{row['f']}\nrate=0")
    for name, edits in zip(stages, pairs):
        (folder/(name+".inp")).write_text("start reactions\n"+edits+"\nend reactions\n")
    return text


def changes(n):
    return [arg for name in stages[:n] for arg in ("-a", name+".inp")]


def rates(direction, order, n, held):
    on = dict(b=(988.19, 988.19, 1e9, 1e9)[n], c=(988.19, 242.41, 2e7, 2e7)[n],
              f=(0, 0, 1e6, 0)[n])
    off = dict(b=(1.01e8, 1e6, 1e10, 1e7)[n])
    if held:
        if n < 2:
            on["b"] = 1e10
            off["b"] = 1e8+1e-8 if n == 0 else 1e-8
        if n == 0:
            on["c"] = 1e10
    if direction != "one":
        off["c"] = (988.19 if direction == "back" else 0, 0, 1e6, 1e6)[n]
    return [on[k] for k in order]+[off[k] for k in order if k in off]


def verify(path, n, direction, order, scene, shared, control, held):
    (sites, links), xyz, labels, total, rng = frame(path)
    bound = int(bool(links))
    assert set(links) == ({0, 1} if bound else set())
    assert sites[1][4] in ("P", "U")
    p = int(sites[1][4] == "P")
    assert p+bound <= 1
    text = (path/"restart.dat").read_text()
    rows = text.split("#Reactions\n")[1].split("#")[0].splitlines()
    values = [float(value) for i, value in enumerate(rows) if rows[i-1] == "1"
              and len(value.split()) == 1 and "e" in value]
    assert values == rates(direction, order, n, held), (path, values, rates(direction, order, n, held))
    before = order[:order.index("f")]
    relative = len(before)
    absolute = relative + int("b" in before) + int("c" in before and direction != "one")
    coupling = [s.split() for s in rows if " flip " in s]
    assert len(coupling) == 2
    for row in coupling:
        assert list(map(int, row[:4])) == [1, absolute, relative, 0]
        chance = 1e8/(1e8+1e-8) if held else 100/101
        assert float(row[-1]) == (chance, 0, 1, 1)[n]
    if held:
        assert (bound, p, total) == (int(n < 2), int(n >= 2), 1), (path, bound, p, total)
    meta, = [s for s in text.splitlines() if " PC1 " in s]
    poses = ((sites, links), xyz, total, rng)
    if shared:
        other, edits, hits = control
        assert poses == other and labels == {"all": bound+edits+hits}
        assert meta.endswith(" PS1 1 "+str(edits)), meta
    else:
        edits, hits = labels["edits"], labels["hits"]
        assert labels["bound"] == bound and " PS1 " not in meta
    assert p == int(scene == "switch")+edits-hits, (path, labels, sites)
    return (poses, edits, hits), [bound, p, edits, hits, total, *[digest(path/f) for f in files]]


def check(case, direction, order, scene, seed, shared, writer, control, held=False):
    folder = RUN/(case+("-shared" if shared else "-separate"))
    make(folder, direction, order, scene, shared, held)
    current = None
    for label, t, n in layout:
        if current is None:
            result = run(folder, folder/label, t, ["-s", str(seed), "-c", "initial.txt"])
            source = result
        else:
            result = run(folder, folder/label, t, ["-r", current/files[0], *changes(n)])
            text = run(folder, folder/(label+"-text"), t, incoming(current, "")+changes(n))
            for part in files:
                assert (result/part).read_bytes() == (text/part).read_bytes(), (folder, label, part)
            if label == "advance":
                direct = run(folder, folder/"no-pause", t, ["-r", source/files[0], *changes(n)])
                for part in files:
                    assert (direct/part).read_bytes() == (result/part).read_bytes(), (folder, part)
            if label == "return":
                for part in files:
                    assert (result/part).read_bytes() == (current/part).read_bytes(), (folder, part)
        data, details = verify(result, n, direction, order, scene, shared, control.get(label), held)
        if not shared:
            control[label] = data
        writer.writerow([case, int(shared), label, t, n, *details])
        current = result


def main(direction):
    held = os.environ.get("HELD", "0") == "1"
    directions = ("one", "zero", "back") if held else (direction,)
    failures = 0
    with (RUN/"stages.tsv").open("w") as out, (RUN/"status.tsv").open("w") as status:
        writer, checks = [csv.writer(f, delimiter="\t", lineterminator="\n") for f in (out, status)]
        writer.writerow("case shared stage step prefix bound P edits hits associations native text rng".split())
        checks.writerow(["case", "result"])
        selected = ((d, *c) for d in directions for c in cases(d)
                    if not held or c[2:] == ("bind", 123))
        for direction, case, order, scene, seed in selected:
            baseline = {}
            try:
                for shared in (False, True):
                    check(case, direction, order, scene, seed, shared, writer, baseline, held)
                reason = "-"
            except (ValueError, AssertionError) as exc:
                failures += 1
                reason = (str(exc) or type(exc).__name__).replace(str(RUN)+"/", "").replace("\t", " ")
                if failures == 1:
                    import traceback
                    traceback.print_exc()
            checks.writerow([case, reason])
            print(case, reason)
            for stream in (out, status):
                stream.flush()
    return int(failures != 0)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    sys.exit(main(sys.argv[2]))
