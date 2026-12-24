"""Verify input controls and a mixed old/new payload round trip on PBS."""
from pathlib import Path
import sys
import tempfile
from zipfile import ZipFile

from round_review import archive, baseline, ledger, original, pack, reports, review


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
    print("Restored original and new payloads")
