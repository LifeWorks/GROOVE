"""Round-trip the original wire records and check the actual files handed to GROOVE."""
from copy import deepcopy
from dataclasses import is_dataclass
import json
from pathlib import Path

import networkx as nx
import numpy as np
import pytest

import groove as g
from groove.model import helpers
from groove.compat import reference
from ionerdss.model.components.instances import InterfaceInstance
from ionerdss.model.graph_based.complexes.subcomplexes import get_unique_fully_connected_subgraphs

# A small coordinate format fixture, no biological structure or external download.
points = [(0, 0, 0), (4, 0, 0), (4, 4, 0), (4, 4, 4), (8, 4, 4), (8, 8, 4)]
lines = ["HEADER    SYNTHETIC GEOMETRY"]
for i, (x, y, z) in enumerate(points, start=1):
    lines.append(f"ATOM  {i:5d}  CA  GLY A{i:4d}    {x:8.3f}{y:8.3f}{z:8.3f}  1.00  0.00           C")
lines.extend(("TER", "END"))
Path("geometry.pdb").write_text("\n".join(lines) + "\n")

io = reference()
assert g.System is io.System
assert helpers.get_unique_fully_connected_subgraphs is get_unique_fully_connected_subgraphs
assert helpers.levenshtein_distance("kitten", "sitting") == 3
assert helpers.Units.from_dict(helpers.Units().to_dict()).to_dict() == helpers.Units().to_dict()
graph = nx.path_graph(3)
nx.set_node_attributes(graph, "X", "type")
nx.set_edge_attributes(graph, "Y", "type")
for reverse in (False, True):
    subgraphs = helpers.get_unique_fully_connected_subgraphs(graph, use_reverse_search=reverse)
    assert sorted(len(h) for h in subgraphs) == [1, 2, 3]
print("PASS registry helper identities, units, string and both graph enumerations")


def roundtrip(system, stem):
    dest = Path(stem + ".json")
    system.to_json(dest)
    source = dest.read_bytes()
    obj = g.load_system(dest)
    assert isinstance(obj, io.System)
    assert obj.get_summary() == system.get_summary()
    assert obj.validate_system() == system.validate_system() == {"errors": [], "warnings": []}
    assert obj.to_dict() == json.loads(source)
    assert obj.designed_coordinates == system.designed_coordinates
    for mol in obj.molecule_instances:
        original = system.molecule_instances.get(mol.name)
        assert mol.molecule_type is obj.molecule_types.get(original.molecule_type.name)
        for field in ("com", "norm", "ref1", "ref2"):
            np.testing.assert_array_equal(getattr(mol, field), getattr(original, field))
        for site, partner in mol.interfaces_neighbors_map.items():
            key = site.get_name()
            assert site is obj.interface_instances.get(key)
            assert site.this_mol is mol
            assert site.interface_type is obj.interface_types.get(site.interface_type.get_name())
            assert site.interface_type.this_mol_type is mol.molecule_type
            np.testing.assert_array_equal(site.absolute_coord,
                                          system.interface_instances.get(key).absolute_coord)
    assert source == dest.read_bytes()
    return obj


cube, rules = g.build_system_from_plat("cube", 10., 1., output_dir="cube")
assert len(rules) == 10
cube_copy = roundtrip(cube, "cube")
assert len(cube_copy.interface_types) == len(cube_copy.interface_instances) == 4
assert len(cube_copy.molecule_instances.get("cube_0").interfaces_neighbors_map) == 4
with pytest.raises(KeyError, match="this_mol_type_name"):
    io.System.from_json("cube.json")
with pytest.raises(KeyError, match="absolute_coords"):
    InterfaceInstance.from_dict(cube.to_dict()["registries"]["interface_instances"][0])
bad = deepcopy(cube.to_dict())
bad["registries"]["interface_instances"][0]["type"] = "missing"
with pytest.raises(ValueError, match="unknown record"):
    g.system_from_dict(bad)
deck = Path("cube/nerdss_files")
assert sorted(file.name for file in deck.iterdir()) == ["cube.mol", "parms.inp"]
assert helpers.parse_mol_file(deck / "cube.mol") == [obj.get_name() for obj in cube.interface_types]
assert g.check_model(deck / "parms.inp") == 99999
print("PASS #663 typed cube JSON and references, 1 template, 4 sites, 10 rules, 2 export files")

Config = helpers.PDBModelHyperparameters
params = Config(generate_visualizations=False)
assert Config.from_dict(params.to_dict()).to_dict() == params.to_dict()
built = g.build_system_from_pdb(str(Path("geometry.pdb").absolute()), workspace_path="local",
                                generate_visualizations=False)
saved = roundtrip(built, "local")
lost = next(iter(io.System.from_json("local.json").molecule_instances))
assert lost.name == "A-A" and lost.molecule_type is None and not lost.com.any()
mol = saved.molecule_instances.get("A_A")
assert mol.molecule_type is saved.molecule_types.get("A")
np.testing.assert_allclose(mol.com, np.mean(points, axis=0) / 10, rtol=1.2e-7, atol=0)
print("PASS #664 exact reload and original failure, analytical center in nm", mol.com.tolist())
out_dir = Path("local/nerdss_files")
text = {f.name: f.read_bytes() for f in out_dir.iterdir()}
assert sorted(text) == ["A.mol", "parms.inp"]
with pytest.raises(ValueError, match="A.mol: center-only template A has no sites"):
    g.check_model(out_dir / "parms.inp")
assert text == {f.name: f.read_bytes() for f in out_dir.iterdir()}
print("PASS #665 standard local path and configuration, empty-site export retained and diagnosed")
for obj in (g.StructureValidationConfig, g.StructureValidationArtifacts, g.StructureAlignmentResult):
    assert is_dataclass(obj) and obj is getattr(io, obj.__name__)
artifacts = g.prepare_structure_validation_for_system(built)
assert isinstance(artifacts, g.StructureValidationArtifacts)
assert artifacts.molecule_counts == artifacts.target_counts == {"A": 1}
assert set(artifacts.nerdss_files) == {"parms", "parms_titrate", "A_mol"}
assert all(f.is_file() and f.stat().st_size for f in artifacts.nerdss_files.values())
target = json.loads(artifacts.target_file.read_text())
np.testing.assert_array_equal(target["designed_coordinates"]["A_A"], mol.com)
assert text == {f.name: f.read_bytes() for f in out_dir.iterdir()}
xyz = np.asarray(points, dtype=float)
observed = xyz[:, [1, 0, 2]] * [-1., 1., 1.] + [2., -1., 3.]
match = g.compare_structure_to_design(xyz, observed)
assert isinstance(match, g.StructureAlignmentResult)
assert match.rmsd <= 1e-13
np.testing.assert_allclose(match.aligned_observed_coordinates, xyz, rtol=0, atol=1e-13)
observed[1, 2] += 1.
mismatch = g.compare_structure_to_design(xyz, observed)
residual = np.sqrt(np.square(mismatch.aligned_observed_coordinates - xyz).sum() / len(xyz))
assert residual > .1
np.testing.assert_allclose(residual, mismatch.rmsd, rtol=1e-14, atol=0)
print("PASS validation output paths, rigid RMSD and perturbed RMSD", match.rmsd, mismatch.rmsd)
