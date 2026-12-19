"""Check serial threshold counts and actual physical retry order in an isolated PBS build."""
from pathlib import Path
import subprocess
import sys


def instrument():
    file = Path("rust/src/assembly/cluster.rs")
    code = file.read_text()
    marker = "let dt = sim.model.dt / steps as f64;"
    assert code.count(marker) == 1
    code = code.replace(marker, '''
        let order = self.pairs.iter().map(|p| {
            let [a,b] = p.owners;
            let mut ends = p.key;
            if sim.slot(ends[0].particle) != a { ends.reverse(); }
            format!("{}:{}-{}:{}",a+1,ends[0].site,b+1,ends[1].site)
        }).collect::<Vec<_>>().join(",");
        eprintln!("checked {} {} {} {}",sim.iteration,sim.rng.next,self.carrier_visits,order);
    ''' + marker)
    marker = "self.redraw(sim, i + 1, dt)?;"
    assert code.count(marker) == 1
    file.write_text(code.replace(marker, '''
        let prior=sim.rng.next;
        self.redraw(sim, i + 1, dt)?;
        eprintln!("retry {} {} {} {} {}",sim.iteration,step,i,prior,sim.rng.next);
    '''))


def decode(log):
    sweeps, retries = [], []
    for line in log.read_text().splitlines():
        if line.startswith(("sweep ", "checked ")):
            tag, step, cursor, *rest = line.split()
            pairs = rest[-1].split(",")
            real = [s for s in pairs if "-0:" not in s]
            carriers = len(pairs)-len(real) if tag == "sweep" else int(rest[0])
            if real:
                sweeps.append((step, cursor, carriers, real))
        elif line.startswith("retry "):
            _, step, sub, i, before, after = line.split()
            retries.append((step, sub, pairs[int(i)], before, after))
    return sweeps, retries


def main(run, base, three):
    summary = run / "threshold.tsv"
    cases = [(f"retry{i}_true", 123) for i in (1, 2, 3)] + [("prefix_true", 5)]
    cases += [(f"dual{i}", i) for i in range(1, 13)] + [(f"three{i}", i) for i in range(1, 65)]
    failures = 0
    with summary.open("w") as out:
        print("case\tstep\tcursor\tcpp\tserial\tcarriers\tphysical\tsubsteps", file=out)
        for name, seed in cases:
            src = (three if name.startswith("three") else base) / name
            log = run / f"{name}.log"
            with log.open("w") as output:
                subprocess.run([run / "cargo/release/nerdss-rs", "-f", "cpp.inp",
                    "--serial-neighbors", "-s", str(seed), "-c", "start.txt", "--out", run / name],
                    cwd=src, stdout=output, stderr=output, check=True, timeout=90)
            stock, a = decode(src / "cpp")
            rust, b = decode(log)
            assert a == b, (name, a, b)
            assert len(stock) == len(rust), name
            for left, right in zip(stock, rust):
                step, cursor, carriers, pairs = right
                n = len(pairs) + carriers
                print(name, step, cursor, left[2]+len(left[3]), n, carriers, len(pairs),
                      10 if n > 30 else 1, sep="\t", file=out)
                if left != right:
                    failures += 1
                    print(name, left, right)
            for i in range(1, 11):
                file = f"RESTARTS/rng_state{i}"
                assert (src/file).read_bytes() == (run/name/file).read_bytes()
            print(name, len(stock), len(a))
    assert failures == 0, failures


if sys.argv[1:] == ["instrument"]:
    instrument()
else:
    main(*map(Path,sys.argv[1:]))
