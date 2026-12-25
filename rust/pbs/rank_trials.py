"""Separate general and dedicated state-change trials on a single MPI owner."""
import csv
from hashlib import sha256
from pathlib import Path
import shlex
import shutil
import subprocess
from zipfile import ZipFile

from rank_clock import root, launch, build, invoke, read, rng, saved


def trials():
    build()
    unit = "check_perform_zeroth_first_order_reactions"
    line, = [shlex.split(line) for line in (root/"build.log").read_text().splitlines()
             if line.startswith("mpicxx ") and " EXEs/nerdss_mpi.cpp " in line]
    objects = [arg for arg in line if arg.startswith("obj/") and arg.endswith(".o")]
    objects.remove("obj/reactions/"+unit+".o")
    source = Path("src/reactions/"+unit+".cpp").read_text()
    enter = "  check_for_unimolecular_reactions("
    general = "\n      ILTableIDs, assocDissocFile);"
    final = '    DEBUG_FIND_MOL("4.43");'
    assert source.count(enter) == source.count(general) == source.count(final) == 1
    source = source.replace(enter, r"""
  auto sample_states = [&]() {
    std::string row;
    for (const auto& m : moleculeList)
      if (!m.isEmpty && !m.isGhosted) row += m.interfaceList.at(0).stateIden;
    return row;
  };
  const auto origin = sample_states();
  const bool state_check = params.hasUniMolStateChange;
#ifdef ONE_STATE_PASS
  params.hasUniMolStateChange = false;
#endif
"""+enter)
    source = source.replace(general, general+r"""
  params.hasUniMolStateChange = state_check;
  const auto middle = sample_states();
""")
    boundary = '  if (DEBUG) {\n'+final
    assert source.count(boundary) == 1
    source = source.replace(boundary, r"""
  std::ofstream states("states.tsv", std::ios::app);
  states << simItr << '\t' << origin << '\t' << middle << '\t' << sample_states() << '\n';
"""+boundary)
    path = Path("src/reactions/trials.cpp")
    path.write_text(source)
    print("Observer", sha256(path.read_bytes()).hexdigest())
    for tag in ("twice", "once"):
        flags = ["-DONE_STATE_PASS"] if tag == "once" else []
        obj = root/(tag+".o")
        cc = ["mpicxx", "-O0", "-std=c++0x", "-I/usr/include", "-Iinclude"]
        subprocess.run([*cc, *flags, "-Dmpi_", "-c", path, "-o", obj], check=True)
        subprocess.run([*cc, "-o", root/tag, root/"trace.cpp", obj, *objects,
                        "-lgsl", "-lgslcblas", "-lm"], check=True)


def execute(mode, control, tag):
    folder = root/(mode+"-"+tag)
    folder.mkdir()
    for name in ("model.inp", "A.mol"):
        shutil.copyfile(control/name, folder/name)
    rc = invoke(folder, [*launch, root/tag, "-f", "model.inp", "-s", "123"])
    assert rc == 0, (folder, rc)
    return folder


def changes(left, right):
    return [sum(a == x and b == y for a, b in zip(left, right)) for x, y in ("UP", "PU")]


def measure(mode, writer, history):
    control = root/"archived"/mode
    base = read(control, "stock")
    assert len(base) == 13
    rust = {}
    for t in range(1, 12):
        dest = f"serial-{t}"
        rc = invoke(control, [root/"cargo/debug/nerdss-rs", "-f", "model.inp", "-s", "123",
                              "--export-cpp", "--until", str(t), "--out", dest])
        assert rc == 0, (mode, t, rc)
        with (control/dest/"copy_numbers_time.dat").open() as f:
            rows = list(csv.reader(f))[1:]
        assert len(rows) == t+1 and rows[0] == base[0]
        rust[t] = rows[-1], (control/dest/"rng_state").read_bytes()[:4996]
    for tag in ("twice", "once"):
        run = execute(mode, control, tag)
        counts = read(run, "stock")
        trials = (run/"states.tsv").read_text().splitlines()
        assert len(trials) == 12 and len(counts) == 13 and counts[0] == base[0]
        previous = "U"*108
        for t, line in enumerate(trials, 1):
            key = [mode, tag, t]
            index, before, mid, after = line.split("\t")
            assert int(index) == t and before == previous
            assert all(len(s) == 108 and set(s) <= {"U", "P"} for s in (before, mid, after))
            history.writerow([*key, before, mid, after])
            first = changes(before, mid)
            second = changes(mid, after)
            retried = sum(a != b and b != c for a, b, c in zip(before, mid, after))
            assert counts[t][1:] == [str(after.count(s)) for s in "UP"]
            assert tag != "once" or before == mid
            record = (run/saved.format(t)).read_bytes()
            state = (run/rng.format(t)).read_bytes()
            stock = [int(counts[t] == base[t]), int(state == (control/rng.format(t)).read_bytes()),
                     int(record == (control/saved.format(t)).read_bytes())]
            serial = [int(counts[t] == rust[t][0]), int(state[:4996] == rust[t][1])] if t < 12 else ["-", "-"]
            row = [*key, *first, *second, retried, *counts[t], *stock, *serial]
            writer.writerow(row)
            print(*row)
            previous = after


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    trials()
    with ZipFile("rust/reports/9ou/rank_inputs.zip") as records:
        records.extractall(root/"archived")
    with (root/"passes.tsv").open("w") as f, (root/"vectors.tsv").open("w") as g:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        history = csv.writer(g, delimiter="\t", lineterminator="\n")
        writer.writerow(("mode calls step general_up general_pu dedicated_up dedicated_pu both "
                         "time U P mpi_counts mpi_rng mpi_record serial_counts serial_rng").split())
        history.writerow("mode calls step before middle after".split())
        for mode in ("stock", "fast"):
            measure(mode, writer, history)
            f.flush()
            g.flush()
