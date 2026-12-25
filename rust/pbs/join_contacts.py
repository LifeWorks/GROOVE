"""Record proposed pre-join site coordinates in the PBS source copy."""
import csv
import math
from pathlib import Path
import sys

target = Path("rust/src/assembly.rs")
marker = "external-contact"
header = ("case step a b side mover other p_kind q_kind p_site q_site "
          "centers minimum radii distance limit px py pz qx qy qz").split()


def instrument():
    source = target.read_text()
    start = source.index("                                if side == 0 {\n", source.index("let overlap = !partner"))
    stop = source.index("                            })\n                        });", start)
    old = source[start:stop]
    assert old.count("distance(trial.position(x), trial.position(y))") == 2
    helper = """                                let contact = |limit: f64| {
                                    let pp = trial.position(x);
                                    let qq = trial.position(y);
                                    let r = distance(pp, qq);
                                    if r < limit && separation >= rule.separation {
                                        let radii = radii.as_ref().unwrap();
                                        eprintln!("external-contact {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
                                            self.iteration, a.particle.0, b.particle.0, side, p.id.0, q.id.0, p.kind, q.kind, s, t,
                                            separation, rule.separation, radii[p.kind]+radii[q.kind], r, limit,
                                            pp[0],pp[1],pp[2],qq[0],qq[1],qq[2]);
                                    }
                                    r < limit
                                };
"""
    new = old.replace("distance(trial.position(x), trial.position(y)) < 1.", "contact(1.)")
    new = new.replace("distance(trial.position(x), trial.position(y))\n                                                    < other.radius",
                      "contact(other.radius)")
    assert new.count("contact(") == 2
    target.write_text(source[:start]+helper+new+source[stop:])


def collect(root):
    found = set()
    with (root/"contacts.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(header)
        for path in sorted(root.glob("*/one.log")):
            case = path.parent.name
            for line in path.read_text().splitlines():
                if not line.startswith(marker+" "):
                    continue
                values = [case, *line.split()[1:]]
                assert len(values) == len(header)
                row = dict(zip(header,values))
                center, minimum, radii, r, limit, *coords = map(float, values[11:])
                assert minimum <= center < radii and 0 <= r < limit
                assert math.isclose(r, math.dist(coords[:3],coords[3:]), abs_tol=1e-12)
                assert row["side"] in ("0","1") and (row["side"] == "1" or limit == 1)
                out.writerow(values)
                found.add(case)
    print("Site rejections outside the COM limit", sorted(found))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    if sys.argv[1] == "instrument":
        instrument()
    else:
        collect(Path(sys.argv[1]))
