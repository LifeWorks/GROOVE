"""Keep both references and the two missing-identity rejections visible."""
import csv
from itertools import product
from pathlib import Path

for diagnostic, file in enumerate(("state_exchange.tsv", "corrected.tsv")):
    with Path(__file__).with_name(file).open() as f:
        rows = list(csv.reader(f, delimiter="\t"))[1:]
    assert [tuple(r[:3]) for r in rows] == list(product(
        ("birthU", "birthP", "loss"), ("1", "17", "123", "832"), ("0", "1e6")))
    for mode, seed, rate, *flags in rows:
        imported = diagnostic or mode != "birthP"
        returned = imported and (diagnostic or (mode,rate) != ("loss","1e6") or seed=="123")
        late = imported and (mode,seed) != ("loss","832")
        assert list(map(int, flags)) == [1, imported, returned, 1, late, returned]
    print(file, "native/from_cpp/to_cpp at steps 1 and 3",
          [sum(int(r[i]) for r in rows) for i in range(3,9)])
