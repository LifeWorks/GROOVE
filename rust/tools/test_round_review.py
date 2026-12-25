"""Verify input controls and a mixed old/new payload round trip on PBS."""
import json
from pathlib import Path
import shutil
import sys
import tempfile
from zipfile import ZipFile

from round_review import archive, baseline, ledger, original, pack, reports, review
import round_profiles


def profiles(campaign, tmp):
    config = json.loads((campaign.folder/"config.json").read_text())
    if not config.get("profiles"):
        return
    (tmp/"config.json").write_text(json.dumps(config))
    receipts, tables = [], []
    references = campaign.references()
    for kind, test in config["profiles"].items():
        job = "335607" if kind == "rigid" else "335738"
        source = reports/("9is/optimized" if kind == "rigid" else "9iu")
        output = tmp/(job+".bcm11")
        output.mkdir()
        receipts.append([job, test, "F", "0"])
        for name, skip in round_profiles.profiles[kind].items():
            data = (source/name).read_bytes()
            assert references[test, name] == (review.normalize(data, skip), skip)
            tables.append([job, test, name, review.digest(data)])
            (output/name).write_bytes(data)
        if kind == "rigid":
            for file in source.glob("*.txt"):
                shutil.copyfile(file, output/file.stem)
    (tmp/"receipts.tsv").write_bytes(review.tsv("job test state exit", receipts))
    (tmp/"tables.tsv").write_bytes(review.tsv("job test file sha256", tables))
    round_profiles.verify(tmp, review, tmp)
    round_profiles.verify(tmp, review)
    for kind, test in config["profiles"].items():
        file = tmp/kind/("traffic.tsv" if kind == "balance" else "steps.tsv")
        raw = file.read_bytes()
        file.write_bytes(raw+b"\n")
        try:
            round_profiles.verify(tmp, review)
        except AssertionError as error:
            assert error.args[0][1] == file.name
        else:
            raise AssertionError("different raw profile accepted")
        file.write_bytes(raw)


def exercise(tmp):
    # Reuse one real content hash, keep one new payload and all four
    # ledger files. Rebuild into a second directory with no raw capture.
    raw = tmp/"capture"
    scratch = tmp/"replay"
    raw.mkdir()
    scratch.mkdir()
    data = b"test\tvalue\nfresh\t1\n"
    with ZipFile(baseline/"raw.zip") as z:
        key = next(name for name in z.namelist() if name.startswith("data/"))
        log = z.read(key)
    assert review.digest(log) == key[5:]
    files = {
        "queue.tsv": b"job\ttest\n1\tfixture\n",
        "receipts.tsv": b"job\tstate\n1\tF\n",
        "outcomes.tsv": f"job\ttest\tlog_sha256\tmanifest_sha256\n1\tfixture\t{key[5:]}\t-\n".encode(),
        "tables.tsv": f"job\ttest\tfile\tsha256\n1\tfixture\tcases.tsv\t{review.digest(data)}\n".encode(),
    }
    for folder in (raw, scratch):
        for name, payload in files.items():
            (folder/name).write_bytes(payload)
    with ZipFile(raw/"raw.zip", "x") as z:
        for name, payload in files.items():
            pack.put(z, name, payload)
        pack.put(z, key, log)
        pack.put(z, "data/"+review.digest(data), data)
    archive(raw, False)
    with ZipFile(raw/"delta.zip") as z:
        assert set(z.namelist()) == set(files) | {"data/"+review.digest(data)}
    (scratch/"delta.zip").symlink_to(raw/"delta.zip")
    archive(scratch, True)
    with ZipFile(scratch/"raw.zip") as z:
        assert z.read(key) == log and z.read("data/"+review.digest(data)) == data
        assert all(z.read(name) == payload for name, payload in files.items())


if __name__ == "__main__":
    if len(sys.argv) != 2 or not __debug__:
        raise SystemExit("supply report stage with assertions enabled")
    campaign = ledger(reports/sys.argv[1])
    review.inputs(True, campaign)
    before, after = original(), campaign.references()
    assert set(before) <= set(after)
    for key in sorted(before):
        if before[key] != after[key]:
            print("Updated", *key)
    print(len(after), "tables,", len(set(after)-set(before)), "added")
    with tempfile.TemporaryDirectory() as tmp:
        exercise(Path(tmp))
        profiles(campaign, Path(tmp))
    print("Restored original and new payloads")
