import ionerdss as io
import traceback
import dataclasses
from pathlib import Path

def check(f):
    try:
        f()
    except Exception:
        traceback.print_exc()
        errors.append(f.__name__)

errors=[]
from pathlib import Path

# A small coordinate format fixture, no biological structure or external download.
points = [(0, 0, 0), (4, 0, 0), (4, 4, 0), (4, 4, 4), (8, 4, 4), (8, 8, 4)]
lines = ["HEADER    SYNTHETIC GEOMETRY"]
for i, (x, y, z) in enumerate(points, start=1):
    lines.append(f"ATOM  {i:5d}  CA  GLY A{i:4d}    {x:8.3f}{y:8.3f}{z:8.3f}  1.00  0.00           C")
lines.extend(("TER", "END"))
Path("geometry.pdb").write_text("\n".join(lines) + "\n")
@check
def cube():
    cube, reactions=io.build_system_from_plat("cube", 10., 1.,output_dir="input")
    print("cube",cube.get_summary(),cube.designed_coordinates,cube.validate_system(),len(reactions))
    cube.to_json("cube.json")
    b=io.System.from_json("cube.json")
    print("back",b.get_summary(),b.designed_coordinates,b.validate_system())
    print("references",[(m.name,m.molecule_type.name) for m in b.molecule_instances])
    print("files",list(Path("input").rglob("*")))

@check
def file():
    from ionerdss.model.pdb.hyperparameters import PDBModelHyperparameters
    a=PDBModelHyperparameters(generate_visualizations=False)
    assert a.to_dict()==PDBModelHyperparameters.from_dict(a.to_dict()).to_dict()
    obj=io.build_system_from_pdb(str(Path("geometry.pdb").absolute()), workspace_path="local",generate_visualizations=False)
    print("file",obj.get_summary(),obj.designed_coordinates,obj.validate_system())
    obj.to_json("local.json")
    restored=io.System.from_json("local.json")
    print("back",restored.get_summary(), restored.designed_coordinates,restored.validate_system())
    print("files",list(Path("local").rglob("*.inp")),list(Path("local").rglob("*.mol")))
    artifacts=io.prepare_structure_validation_for_system(obj)
    print(artifacts)

@check
def alignment():
    shift=[[a+2,b-1,c+3] for a,b,c in points]
    result=io.compare_structure_to_design(points,shift)
    print("rmsd",result.rmsd)
print("failures",errors)
if errors:
    raise SystemExit(1)
