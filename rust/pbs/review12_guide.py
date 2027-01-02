"""Execute the documented commands against a private copy of the archived release study."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys


def block_commands(guide, language):
    page = (guide / "experiment-review.md").read_text(encoding="utf-8")
    return re.findall("^```" + language + r"\n(.*?)^```$", page, re.M | re.S)


def command(folder, label, args, env=None):
    output = Path.cwd()
    run = subprocess.run(args, cwd=folder, env=env, capture_output=True)
    for ext, value in [("stdout", run.stdout), ("stderr", run.stderr)]:
        (output / f"{label}.{ext}").write_bytes(value)
    with (output / "guide-returns.jsonl").open("a", encoding="utf-8") as stream:
        print(json.dumps({"name": label, "command": args, "cwd": str(folder),
                          "exit": run.returncode}), file=stream)
    if run.returncode:
        print(run.stderr.decode(errors="replace")[-600:])
    assert run.returncode == 0, label
    return run.stdout


def terminal(guide, revision):
    directory = Path.cwd()
    cli = Path(shutil.which("groove")).resolve()
    assert cli != Path("/data/fengs/Apps/GROOVE/current/bin/groove").resolve()
    doc, shortcut = block_commands(guide, "bash")
    fish_shortcut, = block_commands(guide, "fish")
    help_text = command(directory, "help", [str(cli), "experiment", "--help"])
    assert all(x in help_text for x in [b"columns PLAN_OR_DIR", b"--column NAME",
                                        b"groove-experiment-review/1", b"seven original files"])
    for shell, options, extra, name in [
            ("bash", ["--noprofile", "--norc", "-eu"], shortcut, "bash-review"),
            ("fish", ["--no-config"], fish_shortcut, "fish-review")]:
        work = directory / shell
        work.mkdir()
        shutil.copytree(os.environ["history"] + "/382242.bcm11/study", work / "study")
        env = dict(os.environ, GUIDES=str(guide))
        print("Installed guide", guide, "executable", cli, "shell", shell)
        for i, line in enumerate([*doc.strip().splitlines(), extra.strip()]):
            output = command(work, f"{shell}-{i}", [shell, *options, "-c", line], env=env)
            if i == 0:
                assert output.strip() == b"groove 1.2.0"
            if i == 1:
                catalog = json.loads(output)
                assert catalog["verified_tasks"] == 9 and catalog["primary"] == "A(c)"
        second, last, all_rows = [json.loads((work / f"{key}.json").read_bytes())
                                 for key in ("row2", "last", "review")]
        assert second["rows"] == [2] and second["times_s"] == ["3e-07"]
        assert last["rows"] == [5] and all_rows["rows"] == [1, 2, 3, 4, 5]
        assert all_rows["analysis"] == {"version": "1.2.0", "revision": revision,
                                        "job_id": os.environ["PBS_JOBID"]}
        assert second["columns"][2]["groups"][0]["observations"][0]["counts"] == [1]
        assert last["columns"][2]["groups"][0]["observations"][0]["counts"] == [0]
        command(work, shell + "-same", ["diff", "-qr", name, "review-multi"])
        command(work, shell + "-source", ["diff", "-qr", "study",
                                       os.environ["history"] + "/382242.bcm11/study"])
    command(directory, "equal", ["diff", "-qr", "bash/review-multi", "fish/review-multi"])
    for f in ["last", "row2", "review"]:
        assert Path("bash", f+".json").read_bytes() == Path("fish", f+".json").read_bytes()
    print("PASS literal review commands, shortcuts, metadata, no changes and identical shell results")


def python(guide, environment, live, offline):
    snippets = block_commands(guide, "python")
    assert len(snippets) == 2 and not (offline / "study").exists()
    for n, (folder, snippet) in enumerate(zip([live, offline], snippets)):
        data = command(folder, f"py-{n}", [str(environment), "-IBc", snippet])
        print(data.decode().strip())
    print("PASS literal Python study comparison and relocated report")


if __name__ == "__main__":
    assert __debug__ and os.environ["PBS_JOBID"]
    if sys.argv[1] == "terminal":
        terminal(Path(sys.argv[2]).resolve(), sys.argv[3])
    elif sys.argv[1] == "python":
        python(*[Path(p).absolute() for p in sys.argv[2:]])
    else:
        raise ValueError("Choose terminal or python")
