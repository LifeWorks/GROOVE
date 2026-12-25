"""Reuse the 9ml plane-first inputs and each completed step-one record."""
import csv
import os
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

from site_switch import root

REPORTS = Path("rust/reports")
INPUT = ("model.inp", "coords", "middle", "active", "pip2.mol",
         "ap2.mol", "clat.mol", "syn.mol", "alt.mol")
RESTART = ("RESTARTS/restart1.dat", "RESTARTS/rng_state1")


def replay(order, rate):
    assert order in ("alt", "both") and rate in ("slow", "stop")
    key = order+"_"+rate
    table = REPORTS/"9ml"/(key+".tsv")
    with table.open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    eligible = {"-".join(r[k] for k in ("first", "case", "label", "seed")):
                r["incoming"] == "import" for r in rows}
    assert len(eligible) == 72 and sum(eligible.values()) == (24 if order == "alt" else 0)
    assert all(r["incoming"] in ("exit--6", "import") for r in rows)
    names = sorted(f"{name}/{part}" for name, available in eligible.items()
                   for part in INPUT + (RESTART if available else ()))
    archive = REPORTS/"9mm/reference"/(key+".zip")
    if "PLANE_SOURCE" in os.environ:
        with (REPORTS/"9ml/receipts.tsv").open() as f:
            source, = (r for r in csv.DictReader(f, delimiter="\t") if r["test"] == key)
        assert source["exit"] == "0" and os.environ["PLANE_SOURCE"] == source["job"]+".bcm11"
        parent = Path(os.environ["PBS_O_WORKDIR"])/"target/pbs"/os.environ["PLANE_SOURCE"]
        assert (parent/"plane_multi.tsv").read_bytes() == table.read_bytes()
        archive = root/"reference.zip"
        with ZipFile(archive, "w") as z:
            for file in names:
                z.writestr(ZipInfo(file), (parent/file).read_bytes(), ZIP_DEFLATED)
    with ZipFile(archive) as z:
        assert z.namelist() == names
        data = {file: z.read(file) for file in names}

    def restore(folder):
        name = folder.name
        for part in INPUT:
            assert data[name+"/"+part] == (folder/part).read_bytes(), (name, part)
        if not eligible[name]:
            return "unavailable"
        (folder/"RESTARTS").mkdir(exist_ok=True)
        for part in RESTART:
            (folder/part).write_bytes(data[name+"/"+part])
        return None

    return restore
