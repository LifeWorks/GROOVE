"""Archive coupled removal histories, including rank-local event records."""
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path
import sys
from zipfile import ZipFile

here = Path(__file__).resolve().parent
spec = spec_from_file_location("archive", here.parent/"9hn/measure.py")
archive = module_from_spec(spec)
spec.loader.exec_module(archive)
import domain_removal_rates as model

driver = "bedd5c8b6b57790d61db7454907c39678fbe6497"
jobs = {"box": 318920, "sphere": 318921}


def replay(root, output=None):
    return archive.replay(root,output,runner=model,sources=jobs,origin=driver,record="removal_rates")


if __name__=="__main__":
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit("measure.py PBS_ROOT OUTPUT")
    dest = Path(sys.argv[2])
    with ZipFile(dest/"rank-files.zip","w") as file:
        (dest/"rates.tsv").write_text(replay(Path(sys.argv[1]),file))
    print("Saved",len(file.namelist()),"files")
