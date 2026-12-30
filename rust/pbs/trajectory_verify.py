"""Independent checks on records and pixels emitted through the X11 desktop."""
import csv
import hashlib
import json
from math import cos, sin, hypot
from pathlib import Path
import struct
import subprocess
import sys

root = Path(sys.argv[1])
assert __debug__


def table(name):
    folder = root / name
    meta = json.loads((folder / "view.json").read_text())
    assert not meta["warning"], meta["warning"]
    assert meta["coordinate_convention"] == "nm from cell center"
    with (folder / "coordinates.csv").open() as stream:
        data = list(csv.DictReader(stream))
    assert [int(x) for x in dict.fromkeys(r["row"] for r in data)] == meta["csv_rows"]
    assert all(int(row["step"]) == meta["step"] and
               float(row["time_us"]) == meta["time_us"] for row in data)
    png = (folder / "frame.png").read_bytes()
    assert png[:8] == b"\x89PNG\r\n\x1a\n"
    w, h = meta["scene_pixels"]
    assert struct.unpack(">II", png[16:24]) == (w, round(h + .114*w))
    assert w == 2400
    print(name, "step", meta["step"], "time_us", meta["time_us"],
          "molecules", len(meta["csv_rows"]), "points", len(data),
          "image", hashlib.sha256(png).hexdigest())
    return meta, data


def xyz(row):
    return tuple(float(row[k + "_nm"]) for k in "xyz")


def project(camera, point, w, h):
    """Two successive rotations followed by an orthographic projection."""
    x, y, z = (a - b for a, b in zip(point, camera["focus_nm"]))
    a = camera["azimuth_rad"]
    b = camera["elevation_rad"]
    x, y = x*cos(a) + y*sin(a), y*cos(a) - x*sin(a)
    y = y*sin(b) + z*cos(b)
    dx, dy = camera["pan_fraction"]
    return (w/2 + min(w, h)*(dx + x/camera["span_nm"]),
            h/2 + min(w, h)*(dy - y/camera["span_nm"]))


def pixels(file):
    w, h = struct.unpack(">II", file.read_bytes()[16:24])
    result = subprocess.check_output(["convert", str(file), "-depth", "8", "rgb:-"])
    assert len(result) == w*h*3

    def color(x, y):
        offset = (int(y)*w + int(x))*3
        return tuple(result[offset:offset+3])
    return color


def check_selection():
    info, rows = table("selected")
    assert info["data_scope"] == "Complex"
    assert info["selected_row"] == 1 and info["csv_rows"] == [1, 2]
    assert info["step"] == 1 and info["time_us"] == 0.3 and info["segment"] == 1
    pdb = Path(info["frame_source"])
    atoms = [line for line in pdb.read_text().splitlines() if line.startswith("ATOM")]
    # The saved PDB has one pair followed by an unbound molecule.
    pair = [line for line in atoms if line[60:66].strip() == atoms[0][60:66].strip()]
    assert len(rows) == len(pair) == 6 and len(atoms) == 9
    assert [r["particle_id"] for r in rows] == ["0"]*3 + ["1"]*3
    for atom, row in zip(pair, rows):
        assert atom.split()[2] == row["site"]
        assert xyz(row) == tuple(float(atom[i:i+8]) - 30 for i in (30, 38, 46))
    record, = json.loads((pdb.parents[1] / "COMPLEXES/1.json").read_text())
    bond, = record["bonds"]
    saved, = info["full_frame_bonds"]
    assert info["bond_data_recorded"] is True
    assert saved["label"] == bond["type"] and info["links_drawn"] == 1
    for j, end in enumerate(("a", "b"), 1):
        assert saved[end] == dict(row=bond[f"molindex{j}"] + 1, site=bond[f"site{j}"])
    # The screen test first clicks the upper center in the opening view,
    # then uses the inspector's link to select its actual partner.
    initial = [tuple(float(line[i:i+8]) - 30 for i in (30, 38, 46))
               for line in (pdb.parent / "0.pdb").read_text().splitlines()
               if line.startswith("ATOM")]
    bounds = [(min(v), max(v)) for v in zip(*initial)]
    view = dict(info["view"], focus_nm=[(a+b)/2 for a, b in bounds],
                span_nm=1.35*sum((b-a)**2 for a, b in bounds)**.5)
    x, y = project(view, xyz(rows[3]), 885, 382)
    assert hypot(21+x-549, 146+y-277) < 1
    print("Projected row 2", round(x+21, 2), round(y+146, 2), "then followed partner to row 1")
    # Read the exported pixels at the projected centers and bond, not
    # only the image header. The label area begins above the scene.
    w, h = info["scene_pixels"]
    sample = pixels(root / "selected/frame.png")
    pts = []
    for row in rows:
        x, y = project(info["view"], xyz(row), w, h)
        y += round(.062*w)
        pts.append((x, y))
        r, g, b = sample(x, y)
        assert g > r and b > r, (row, r, g, b)
    a, b = pts[1], pts[5]
    r, g, b = sample(*[(p+q)/2 for p, q in zip(a, b)])
    assert r > g > b and r > 200, (r, g, b)
    # The exported scale is proportional to the physical distance.
    scale = info["view"]["scale_bar_nm"]
    length = min(w, h)*scale/info["view"]["span_nm"]
    x0 = w*.023
    y0 = h + w*.09
    assert max(sample(x0+length*.9, y0)) < 160
    assert min(sample(x0+length*1.05, y0)) > 225
    print("PASS all PDB points in selected group, source bond, symbols, scale and selected site pixels")


def check_states():
    info, data = table("states")
    src = Path(info["frame_source"])
    with (src.parent / "copy_numbers_time.dat").open() as f:
        final = list(csv.DictReader(f))[-1]
    assert info["state_filter"] == "ser~P" and info["step"] == 10
    assert float(final["Time (s)"]) * 1e6 == info["time_us"] == 1
    assert int(final["A(ser~P)"]) == info["visible"] == 7
    assert len(data) == 14 and all(r["state"] == "ser~P" for r in data)
    assert len({int(r["particle_id"]) for r in data}) == 7
    print("PASS saved state filter matches the independent count series")


def check_large():
    info, data = table("large")
    assert info["step"] == 30 and info["time_us"] == 3 and info["visible"] == 32768
    assert not info["bond_data_recorded"]
    assert len(data) == 65536
    src = Path(info["frame_source"])
    with src.open() as f:
        for step in range(0, 31, 10):
            assert int(f.readline()) == len(data)
            assert f.readline().strip() == f"iteration: {step}"
            for i, row in enumerate(data):
                name, x, y, z = f.readline().split()
                if step == info["step"]:
                    assert int(row["row"]) == 1 + i//2
                    assert row["site"] == (name.lower() if i % 2 else "COM")
                    assert row["type"] == name
                    assert xyz(row) == tuple(map(float, (x, y, z)))
                    assert not (row["particle_id"] or row["state"] or row["group"])
    print("PASS step 30 matches all 65536 unrounded center and site entries from v0.7.0")


def check_project():
    info, rows = table("recorded frames β/direct/1/frame-001")
    assert info["state_filter"] == "In a complex"
    assert info["step"] == 1 and info["time_us"] == .3
    assert not info["bond_data_recorded"] and not info["full_frame_bonds"]
    assert info["visible"] == 2 and len(rows) == 6
    assert {r["row"] for r in rows} == {"1", "2"}
    assert len({r["group"] for r in rows}) == 1 and rows[0]["group"]
    camera = info["view"]
    assert camera["azimuth_rad"] != .53 and camera["elevation_rad"] != .38
    dx, dy = camera["pan_fraction"]
    assert dx < 0 < dy
    sample = pixels(root / "recorded frames β/direct/1/frame-001/frame.png")
    w, h = info["scene_pixels"]
    for row in rows:
        if row["site"] == "COM":
            x, y = project(camera, xyz(row), w, h)
            r, g, b = sample(x, y + round(.062*w))
            assert g > r and b > r
    print("PASS Results to 3D, orbit, pan, group-only filter and projected centers without guessed edges")


check_project()
check_selection()
check_states()
check_large()
print("PASS independent desktop readback")
