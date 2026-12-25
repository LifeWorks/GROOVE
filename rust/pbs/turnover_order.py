"""Track live rows across hole reuse with fresh C++ and a tagged step-zero restart."""
import csv
from pathlib import Path
import subprocess

from site_switch import cpp, rust, root
from stateless_turnover import run
from coupled_turnover import invoke
from turnover_bridge import marker, read


def frames(directory):
    # A fresh C++ XYZ header may still count retired bodies (#7).
    lines = (directory/"trajectory.xyz").read_text().splitlines()
    heads = [i for i, row in enumerate(lines) if row.startswith("iteration: ")]
    result = {}
    for i, end in zip(heads, heads[1:]+[len(lines)+1]):
        t = int(lines[i].split()[-1])
        rows = lines[i+1:end-1]
        assert len(rows) % 3 == 0 and all(row.split()[0] == "A" for row in rows)
        groups = [tuple(rows[j:j+3]) for j in range(0, len(rows), 3)]
        assert len(set(groups)) == len(groups)
        # Shutdown may reorder whole bodies after the scheduled output.
        if t in result:
            assert t == 10 and len(result[t]) == 1
            assert sorted(result[t][0][1]) == sorted(groups)
        result.setdefault(t, []).append((int(lines[i-1]), groups))
    return result


def permutation(before, after):
    if before == after:
        return "equal"
    if sorted(before) == sorted(after):
        return ",".join(str(after.index(body)) for body in before)
    return "different"


def observe(d, seed):
    invoke(d, "zero", [rust, "-f", "model.inp", "-c", "coords", "-s", str(seed),
                       "--serial-neighbors", "--export-cpp", "--until", "0", "--out", "zero"])
    zero = d/"zero"
    assert marker(zero/"restart.dat") == (0, 2, [0, 1])
    with (zero/"return.log").open("w") as out:
        status = subprocess.run([cpp, "-r", "restart.dat", "-s", str(seed)], cwd=zero,
                                stdout=out, stderr=out, timeout=45).returncode
    assert status == 0
    expected, original, tagged = (frames(path) for path in (d/"rs", d/"DATA", zero/"DATA"))
    assert set(expected) == set(original) == set(range(11))
    assert set(range(1, 11)) <= set(tagged)
    for t in range(1, 11):
        n, bodies = expected[t][0]
        old_n, old = original[t][0]
        tagged_n, new = tagged[t][0]
        assert n == 3*len(bodies) and len(old) == len(bodies)
        state = (d/f"rs/RESTARTS/rng_state{t}").read_bytes()[:4996]
        assert state == (d/f"RESTARTS/rng_state{t}").read_bytes()[:4996]
        rng = state == (zero/f"RESTARTS/rng_state{t}").read_bytes()[:4996]
        step, issued, ids = marker(zero/f"RESTARTS/restart{t}.dat")
        assert step == t and len(ids) == len(new)
        terminal = []
        for history in (original, tagged):
            if len(history[t]) == 2:
                count, last = history[t][1]
                terminal.extend((count, permutation(last, history[t][0][1])))
            else:
                terminal.extend(("-", "-"))
        yield (t, n, old_n, tagged_n, permutation(old, bodies), issued,
               ",".join(map(str, ids)) or "-", permutation(new, bodies), int(rng), *terminal)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    records = read(Path("rust/reports/9jh/order/bridge.tsv"))
    with (root/"reuse.tsv").open("w") as f:
        table = csv.writer(f, delimiter="\t", lineterminator="\n")
        table.writerow(("order seed rate step rows cpp_rows tagged_rows fresh issued ids tagged_xyz tagged_rng "
                        "shutdown_rows shutdown_order tagged_shutdown_rows tagged_shutdown_order").split())
        for row in records:
            if row["mode"] != "both":
                continue
            order, seed, rate = row["order"], int(row["seed"]), row["loss_rate"]
            print(order, seed, rate)
            got = [order, "both", seed, rate, *run(order, "both", seed, rate)]
            assert list(map(str, got)) == list(row.values())
            for values in observe(root/f"{order}-both-{seed}-{rate}", seed):
                table.writerow([order, seed, rate, *values])
            f.flush()
