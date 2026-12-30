"""Two installations of one wheel against retained PBS 378383 records."""
import copy
import importlib.util
import json
from pathlib import Path
import sys
from unittest.mock import patch

import groove as g
from groove import ModelProject, SystemRecords
from groove.model import System
from groove.model import ModelProject as Project

bare = sys.argv[1] == "base"
assert bare == (importlib.util.find_spec("ionerdss") is None)
assert Project is ModelProject and System is g.System
if bare:
    assert g.System is SystemRecords
    assert all(importlib.util.find_spec(pkg) is None for pkg in ("numpy", "pandas", "PyQt6"))
    try:
        g.compat.System
    except ImportError as exc:
        assert "compat" in str(exc)
    else:
        raise AssertionError("original System should require compat")
else:
    import ionerdss
    assert g.System is g.compat.System is ionerdss.System


def rejects(callback, exception=ValueError):
    try:
        callback()
    except exception:
        return
    raise AssertionError(f"expected {exception}")


dest = Path(sys.argv[1])
dest.mkdir()
fixture = Path("source/rust/tests/fixtures/sites/replay")
with patch("subprocess.Popen", side_effect=AssertionError("expected in-process Rust model")):
    p = ModelProject(fixture / "model.inp", coordinates=fixture / "coords.txt")
    assert p.to_json() == Path("cli.json").read_text(encoding="utf-8")
    assert p.input == "model.inp" and p.coordinates == "coords.txt" and not p.optimized
    assert p.last_iteration == 4 and p.step_us == .3 and p.reaction_count == 1
    assert p.geometry[0]["file"] == "A.mol"
    assert p.geometry[0]["copies"] == 3 and p.geometry[0]["sites"][0]["name"] == "c"
    assert list(p.geometry[0]["sites"][0]["offset_nm"]) == [-1.515335, .33318, .701461]
    assert p.inventory()[1][0][3:] == ("nItr", "5")
    assert len(p.inventory("A.mol")[1]) > 2
    other = p.edit("nItr", "6", section="parameters")
    assert other.last_iteration == 5 and p.last_iteration == 4
    other = other.edit("q", "-1 2 3", file="A.mol")
    assert list(other.geometry[0]["sites"][1]["offset_nm"]) == [-1, 2, 3]
    assert other.with_text("model.inp", p.files["model.inp"]).last_iteration == 4
    rejects(lambda: p.edit("nItr", "0.25"))
    rejects(lambda: p.edit("nItr", "6", section="parameters", reaction="other"))
    rejects(lambda: p.with_text("A.mol", "Name = impossible"))
    rejects(lambda: p.inventory("absent.mol"))
    rejects(lambda: p.save("cli.json"))
    snap = dest / "edited β.json"
    other.save(snap)
    assert ModelProject.open(snap).to_json() == ModelProject.from_json(other.to_json()).to_json()
    inp = ModelProject.open(snap).export(dest / "restored β")
    assert g.check_model(inp) == 5 and Path(inp).read_bytes() == other.files["model.inp"].encode()
    rejects(lambda: p.export(dest / "restored β"))
    rejects(lambda: SystemRecords.from_json(snap))
print("PASS CLI and wheel emit the same project, validated edits, geometry, export and invalid inputs")
for stem in ("cube", "local"):
    archive = Path("reference") / (stem + ".json")
    original = archive.read_bytes()
    rejects(lambda: ModelProject.open(archive))
    src = json.loads(original)
    obj = g.load_system(archive)
    view = SystemRecords.from_dict(src)
    assert isinstance(obj, g.System) and view.to_dict() == obj.to_dict() == src
    assert obj.get_summary() == view.get_summary()
    assert obj.designed_coordinates == view.designed_coordinates
    assert obj.validate_system() == view.validate_system() == {"errors": [], "warnings": []}
    for row in view.molecule_instances:
        assert row.molecule_type is view.molecule_types.get(row.type)
        assert list(row.com) == list(obj.molecule_instances.get(row.name).com)
        for site in row.interfaces_neighbors_map:
            assert site is view.interface_instances.get(site.name)
            assert site.this_mol is row and site.interface_type.this_mol_type is row.molecule_type
            assert list(site.absolute_coord) == list(obj.interface_instances.get(site.name).absolute_coord)
    a = dest / archive.name
    view.to_json(a)
    assert SystemRecords.from_json(a).to_dict() == src
    rejects(lambda: view.to_json(a), FileExistsError)
    src["metadata"].clear()
    assert view.to_dict() == json.loads(original)
    assert archive.read_bytes() == original
    print("PASS original records, identity, summary, links, coordinates and units", stem)
cube = SystemRecords.from_json("reference/cube.json").to_dict()
for field, value in [("com", [0, 1]), ("norm", [1, float("nan"), 3]), ("type", "missing")]:
    bad = copy.deepcopy(cube)
    bad["registries"]["molecule_instances"][0][field] = value
    rejects(lambda: g.system_from_dict(bad))
bad = copy.deepcopy(cube)
bad["registries"]["molecule_types"] *= 2
rejects(lambda: SystemRecords.from_dict(bad))
bad = copy.deepcopy(cube)
bad["registries"]["interface_instances"].pop()
rejects(lambda: SystemRecords.from_dict(bad))
empty = SystemRecords("empty")
assert g.System("empty").get_summary() == empty.get_summary()
assert g.System("empty").validate_system() == empty.validate_system()
assert empty.units.coords == "nm" and empty.units.D_trans == "nm^2/µs"
# Check reciprocal references in a minimal graph. Names include underscores.
m = cube["registries"]
m["interface_types"] = [dict(m["interface_types"][0], partner_interface_type="4cube4cube1")]
m["molecule_instances"] = [
    dict(m["molecule_instances"][0], name=name, interfaces=[
        dict(interface_name=f"{name}_{other}_1", partner_molecule=other)])
    for name, other in [("one_a", "two_b"), ("two_b", "one_a")]
]
m["interface_instances"] = [dict(m["interface_instances"][0], name=mol["interfaces"][0]["interface_name"])
                            for mol in m["molecule_instances"]]
view = SystemRecords.from_dict(cube)
left, right = view.interface_instances
assert left.partner_interface is right and right.partner_interface is left
assert left.this_mol.interfaces_neighbors_map[left] is right.this_mol
assert view.to_dict() == cube
if bare:
    assert not set(("numpy", "ionerdss", "pandas", "PyQt6")).intersection(sys.modules)
print("PASS reciprocal references, missing links, empty system, duplicate IDs and invalid vectors", sys.argv[1])
