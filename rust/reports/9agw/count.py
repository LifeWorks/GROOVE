"""Count source at the published tag and the measured solver commit."""
from difflib import SequenceMatcher
from pathlib import Path
import re
import subprocess

native = ("mpi/src/main.rs", "mpi/src/transport.rs", "mpi/build.rs", "hybrid/src/main.rs")
portable = tuple("rsmpi/src/"+f+".rs" for f in ("main", "hybrid", "lib", "layout", "timings"))


def source(paths):
    return [subprocess.check_output(["git", "show", rev+":rust/"+f], text=True).splitlines()
            for f in paths]


def code(files):
    return [s.strip() for lines in files for s in lines
            if re.search(r"\w", s) and not s.lstrip().startswith("//")]


print("revision\tnative_lines\tportable_lines\tshared_metrics\tcommon_blocks\tcommon_lines"
      "\tnative_examples\tportable_examples\tnative_pbs\tmpi_imports_core")
for rev in ["v0.3.1", "8b817a1d23339aba301298cb9468bb51ce942ab7"]:
    direct, rsmpi = source(native), source(portable)
    shared = 0 if rev == "v0.3.1" else len(source(("src/distributed/metrics.rs",))[0])
    blocks = [block for block in SequenceMatcher(None, code(direct), code(rsmpi), autojunk=False)
              .get_matching_blocks() if block.size >= 3]
    files = subprocess.check_output(["git", "ls-tree", "-r", "--name-only", rev, "rust"], text=True).splitlines()

    def matches(pattern, paths):
        result = subprocess.run(["git", "grep", "-l", "-E", pattern, rev, "--", *paths],
                                text=True, capture_output=True)
        assert result.returncode in (0, 1), result.stderr
        return len(result.stdout.splitlines())

    fields = (rev, sum(map(len,direct)), sum(map(len,rsmpi)), shared,
              len(blocks), sum(b.size for b in blocks),
              sum(bool(re.fullmatch(r"rust/(mpi|hybrid)/examples/[^/]+\.rs", f)) for f in files),
              sum(bool(re.fullmatch(r"rust/rsmpi/examples/[^/]+\.rs", f)) for f in files),
              matches("nerdss-rs-(mpi|hybrid)", ["rust/pbs/*.pbs"]),
              matches(r"(mpi::|mpi_sys::|ompi_mpi_|MPI_(Init|Finalize|Comm_rank|Allgather|Alltoall|Bcast)\()", ["rust/src/*.rs"]))
    print(*fields, sep="\t")
