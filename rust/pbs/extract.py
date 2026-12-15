"""Regenerate compact reference records from a completed reference.pbs job."""
from pathlib import Path
import sys


def digest(rows):
    h = 0xcbf29ce484222325
    for byte in rows:
        h = ((h ^ byte) * 0x100000001b3) & 0xffffffffffffffff
    return f"{h:016x}"


def extract(root, name):
    source = root / name
    dest = Path(__file__).resolve().parents[1] / "tests" / "fixtures" / name
    dest.mkdir(exist_ok=True, parents=True)
    lines = (source / "short.inp").read_text().splitlines()
    (dest / "short.inp").write_text("\n".join(s.rstrip() for s in lines).rstrip() + "\n")
    data = source / "DATA"
    (dest / "counts.csv").write_bytes((data / "copy_numbers_time.dat").read_bytes())
    files = ["system.psf", "initial_crds.xyz", "histogram_complexes_time.dat", "mono_dimer_time.dat"]
    (dest / "outputs.txt").write_text(
        "".join(f"{name} {digest((data / name).read_bytes())}\n" for name in files)
    )
    lines = (data / "trajectory.xyz").read_bytes().splitlines(keepends=True)
    offsets = [i for i, line in enumerate(lines) if line.startswith(b"iteration: ")]
    assert len(offsets) == 5
    records = []
    for i, end in zip(offsets, offsets[1:] + [len(lines) + 1]):
        step = int(lines[i].split()[1])
        declared = int(lines[i - 1])
        rows = lines[i + 1:end - 1]
        if declared != len(rows):
            assert (name, step, declared, len(rows)) == ("create_destroy", 39, 274, 270)
        records.append(f"{step} {declared} {len(rows)} {digest(b''.join(rows))}\n")
    (dest / "frames.txt").write_text("".join(records))


if __name__ == "__main__":
    for case in ["create_destroy", "unimolecular_reverse"]:
        extract(Path(sys.argv[1]), case)
    single = Path(sys.argv[1]) / "one" / "DATA" / "restart.dat"
    dest = Path(__file__).resolve().parents[1] / "tests/fixtures/unimolecular_reverse"
    if single.exists():
        lines = single.read_text().splitlines()
        (dest / "one-particle.txt").write_text("\n".join(s.rstrip() for s in lines).rstrip() + "\n")
    rigid = Path(sys.argv[1]) / "rigid.txt"
    if rigid.exists():
        (dest.parent / "rigid/cpp-motion.txt").write_bytes(rigid.read_bytes())
    pair = Path(sys.argv[1]) / "pair.txt"
    if pair.exists():
        (dest.parent / "pair/cpp-kernels.txt").write_bytes(pair.read_bytes())
        for name in ("ordinary", "cycle", "bound"):
            data = pair.parent / f"pair-{name}" / "DATA"
            for filename, label, width in (("copy_numbers_time.dat", "counts", 1),
                                            ("trajectory.xyz", "frames", 6)):
                rows = (data / filename).read_bytes().splitlines(keepends=True)
                # When the last iteration is also a write step C++ emits it twice.
                assert rows[-width:] == rows[-2*width:-width]
                path = dest.parent / "pair" / f"{name}-{label}.txt"
                path.write_bytes(b"".join(rows[:-width]))
    sweep = Path(sys.argv[1]) / "sweep"
    if sweep.exists():
        for case in (dest.parent / "sweep/cases.txt").read_text().splitlines():
            filename = case.split()[0] + ".trace"
            (dest.parent / "sweep" / filename).write_bytes((sweep / filename).read_bytes())
    comparison = Path(sys.argv[1]) / "comparison"
    if comparison.exists():
        # Derive expectations only from C++. Check and strip duplicate endpoints.
        folder = dest.parent / "sweep"
        (folder / "paired.inp").write_bytes((comparison / "paired.inp").read_bytes())
        records = []
        for seed in range(1, 25):
            data = comparison / f"cpp-{seed}" / "DATA"
            hashes = [str(seed)]
            for filename in ("initial_crds.xyz", "final_coords.xyz"):
                hashes.append(digest((data / filename).read_bytes()))
            for filename in ("copy_numbers_time.dat", "mono_dimer_time.dat"):
                rows = (data / filename).read_bytes().splitlines(keepends=True)
                assert len(rows) == 53 and rows[-2] == rows[-1]
                hashes.append(digest(b"".join(rows[:-1])))
            blocks = (data / "histogram_complexes_time.dat").read_bytes().split(b"Time (s): ")
            assert blocks.pop(0) == b"" and len(blocks) == 52 and blocks[-1] == blocks[-2]
            histogram = bytearray()
            for block in blocks[:-1]:
                stamp, *counts = block.splitlines(keepends=True)
                histogram.extend(b"Time (s): " + stamp + b"".join(sorted(counts)))
            hashes.append(digest(histogram))
            records.append(" ".join(hashes) + "\n")
        (folder / "paired-digests.txt").write_text("".join(records))
