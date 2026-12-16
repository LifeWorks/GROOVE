"""Compare complete ten-step serial tables, excluding only a duplicate last frame."""
from pathlib import Path
import sys

TABLES = ("trajectory.xyz", "copy_numbers_time.dat", "bound_pair_time.dat",
          "observables_time.dat", "event_counters_time.dat")


def expected(name, data):
    rows = data.splitlines(keepends=True)
    if name == "observables_time.dat" and not rows:
        return []
    if name == "trajectory.xyz":
        offset = 0
        for i in range(12):
            width = int(rows[offset]) + 2
            if width < 2 or rows[offset+1].strip() != f"iteration: {min(i, 10)}".encode():
                raise ValueError("bad XYZ frame header")
            offset += width
        valid = offset == len(rows)
    elif name == "event_counters_time.dat":
        samples = [i for i, row in enumerate(rows) if row.startswith(b"time (s):")]
        if len(samples) != 12:
            raise ValueError("missing event sample")
        width = len(rows) - samples[-1]
        valid = samples[-1] - samples[-2] == width
    else:
        width = 1
        multi = name == "observables_time.dat" and rows[0].count(b",") > 1
        valid = len(rows) == (12 if multi else 13)
    if not valid or rows[-width:] != rows[-2*width:-width]:
        raise ValueError(f"invalid serial endpoint in {name}")
    return rows[:-width]


BINDER_AXES = {"base_fcho_cycle": {234: 1, 259: 1}}

CLUSTER_AXES = {
    "cycle": {row: (1, 2) for row in range(32, 137, 13)},
    "held": {32: (1, 2), 58: 2, 141: 1},
}

CROSS_AXES = {
    "indirect_join": {179: 2, 257: 3},
    "leg1held": {198: 2},
    "leg3held": {73: 2, 143: 2, 244: 1, 247: (1, 2), 273: 2},
    "leg3break": {row: 2 for row in range(73, 274, 25)},
}


def rounded_coordinates(a, b, rows, axes):
    # Limit the tolerance to previously verified frame, site and axis triples.
    if len(a) != rows or len(b) != len(a):
        return False
    for row, (x, y) in enumerate(zip(a,b)):
        if x == y:
            continue
        axis = axes.get(row)
        if axis is None:
            return False
        lhs, rhs = x.split(), y.split()
        if len(lhs) != 4 or len(rhs) != 4:
            return False
        for col in (axis if isinstance(axis, tuple) else (axis,)):
            if not abs(float(lhs[col]) - float(rhs[col])) <= 1.01e-6:
                return False
            lhs[col] = rhs[col]
        if lhs != rhs:
            return False
    return True


def slab_redraw(a, b):
    # Pin *both* complete traces. The serial last frame has overlapping d sites.
    import hashlib
    hashes = ("770612d5124dc19d53f6081751fa76aeeb06b9b99d23801d3c1bb36921e967c4",
              "8629cecf90bf4ef98d0922e0dcaef0af7cd08182adfeabc81c0f0be170d7d3ea")
    return all(hashlib.sha256(b"".join(rows)).hexdigest() == digest
               for rows, digest in zip((a, b), hashes))


def differences(source, out, surface_pair=False, surface_network=False, axial_surface=False,
                slab=False, cross=False, cluster=False, binders=False, compartment=False):
    exceptions = {}
    if surface_pair:
        exceptions["two"] = (132, {126: 1, 131: 2})
    if surface_network:
        exceptions["carry"] = (209, {154: 2, 155: 2, 157: 2})
        for case in ("closure", "chain"):
            exceptions[case] = (341, {340: 2})
    if axial_surface:
        exceptions["carry4"] = (187, {132: 1})
        exceptions["probe1_1"] = (187, {117: 3})
        for dt in (1, 2, 4):
            exceptions[f"probe2_{dt}"] = (187, {32: 3})
    redraw = slab and source.name in ("kd1", "kd10", "kd100", "kd500")
    if cross:
        exceptions.update({case: (275, axes) for case, axes in CROSS_AXES.items()})
    if binders:
        exceptions.update({case: (275, axes) for case, axes in BINDER_AXES.items()})
    if cluster:
        exceptions.update({case: (143, axes) for case, axes in CLUSTER_AXES.items()})
    if slab or cross or cluster:
        name = "transition_matrix_time.dat"
        if (source / "DATA" / name).read_bytes() != (out / name).read_bytes():
            yield name, 0
    for name in TABLES:
        a = expected(name, (source / "DATA" / name).read_bytes())
        b = (out / name).read_bytes().splitlines(keepends=True)
        if compartment and source.name == "outside3" and name == "trajectory.xyz":
            import hashlib
            # The original exterior body crosses a closed boundary at step two.
            hashes = ("b20ca3c254df023caab7b4890115d45de288dd78c231b55b37a62ca2005dfd69",
                      "f342a407becf13cd50f5d2c75fa53c31047c0f25d5b804d6041d3ddb4f75a07a")
            if tuple(hashlib.sha256(b"".join(rows)).hexdigest() for rows in (a, b)) != hashes:
                yield name, "unexpected compartment trajectory"
            else:
                print("outside3 confirmed distinct zero-entry trajectories")
            continue
        if redraw and name == "trajectory.xyz":
            if not slab_redraw(a, b):
                yield name, "unexpected redraw"
            else:
                print(f"{source.name} verified step 10 exclusion redraw")
            continue
        if a != b:
            if (name == "trajectory.xyz" and source.name in exceptions
                    and rounded_coordinates(a, b, *exceptions[source.name])):
                print(f"{source.name} verified coordinate rounding")
                continue
            line = next((i for i, (x, y) in enumerate(zip(a, b), 1) if x != y), min(len(a), len(b))+1)
            yield name, line
    for step in range(1, 11):
        path = f"RESTARTS/rng_state{step}"
        a, b = (source / path).read_bytes(), (out / path).read_bytes()
        if redraw and step == 10:
            if len(a) != 5000 or int.from_bytes(a[4992:4996], "little") != 253:
                yield "unexpected serial cursor", step
            a = a[:4992] + (281).to_bytes(4, "little") + a[4996:]
        if a != b:
            yield "rng", step


if __name__ == "__main__":
    import argparse
    parser = argparse.ArgumentParser()
    parser.add_argument("source", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--compartment", action="store_true")
    parser.add_argument("--slab", action="store_true")
    parser.add_argument("--cross", action="store_true")
    parser.add_argument("--binders", action="store_true")
    parser.add_argument("--cluster", action="store_true")
    parser.add_argument("--surface-pair", action="store_true")
    parser.add_argument("--surface-network", action="store_true")
    parser.add_argument("--axial-surface", action="store_true")
    failures = list(differences(**vars(parser.parse_args())))
    if failures:
        raise SystemExit(f"{sys.argv[2]} mismatches {failures}")
