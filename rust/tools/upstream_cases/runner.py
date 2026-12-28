"""PBS-only small comparisons. Every invocation gets a fresh working directory."""
import hashlib
import os
from pathlib import Path
import socket
import subprocess

SRC = Path.cwd()
RUN = SRC.parent
TEST = SRC / "rust/tests/fixtures"
CASES = RUN / "cases"
RUST = RUN / "cargo/debug/nerdss-rs"
DATA = RUST.with_name("nerdss-data")
MPI = RUST.with_name("nerdss-rs-mpi")


def peer(key, name):
    return RUN.parent / (os.environ[key] + ".bcm11") / "peer/bin" / name


CPP = peer("SERIAL", "nerdss")
CONVERT = peer("SERIAL", "restart_convert")
LEGACY = peer("LEGACY", "nerdss_legacy")
CPP_MPI = peer("MPI", "nerdss_mpi")
LAUNCH = ["mpiexec", "--host", socket.gethostname() + ":2", "--bind-to", "none",
          "--mca", "pml", "ob1", "--mca", "btl", "self," + os.environ.get("GROOVE_OMPI_SHM", "vader"), "-np", "2"]


def invoke(case, exe, *args, bad=False, inputs=None, timeout=90):
    out = CASES / case
    out.mkdir()
    for name, value in (inputs or {}).items():
        if isinstance(value, bytes):
            (out / name).write_bytes(value)
        else:
            (out / name).write_text(value)
    cmd = (LAUNCH if exe in (MPI, CPP_MPI) else []) + [str(exe), *map(str, args)]
    log = out / "run.log"
    (out / "command.txt").write_text("\n".join(map(str, cmd)) + "\n")
    with log.open("wb") as stream:
        proc = subprocess.run(cmd, cwd=out, stdout=stream, stderr=subprocess.STDOUT, timeout=timeout)
    if (bad and proc.returncode <= 0) or (not bad and proc.returncode):
        raise AssertionError((case, proc.returncode, log.read_text(errors="replace")[-1000:]))
    print("PASS", case, "exit", proc.returncode)
    return out


def identical(files, label):
    files = list(files)
    assert len(files) >= 2 and all(p.stat().st_size for p in files), (label, files)
    digests = {hashlib.sha256(p.read_bytes()).hexdigest() for p in files}
    assert len(digests) == 1, (label, files, digests)
    print("MATCH", label, len(files), digests.pop())
