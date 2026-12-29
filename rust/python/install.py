"""Install a GROOVE wheel in a new virtual environment using only local packages."""
from argparse import ArgumentParser
from pathlib import Path
import os
import shlex
import subprocess
import sys
import venv


PROFILES = {
    "base": "",
    "analysis": "analysis",
    "plots": "plots",
    "notebook": "notebook",
    "compat": "compat",
    "movie": "movie",
    "simularium": "simularium",
    "desktop": "desktop",
    "full": "full",
}


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("wheel", type=Path, help="local groove_nerdss wheel")
    parser.add_argument("prefix", type=Path, help="new virtual environment directory")
    parser.add_argument("--profile", default="base", choices=PROFILES)
    parser.add_argument("--wheelhouse", type=Path, help="local directory of third-party wheels")
    args = parser.parse_args()
    if sys.version_info < (3, 10):
        parser.error("run the installer with Python 3.10 or newer")
    wheel = args.wheel.resolve()
    if not wheel.is_file() or not wheel.match("groove_nerdss-*.whl"):
        parser.error(f"expected a local GROOVE wheel, got {wheel}")
    if args.prefix.exists() or args.prefix.is_symlink():
        parser.error(f"choose a new environment directory, {args.prefix} already exists")
    extras = PROFILES[args.profile]
    if extras and args.wheelhouse is None:
        parser.error(f"profile {args.profile} requires --wheelhouse DIR")
    if args.wheelhouse is not None and not args.wheelhouse.is_dir():
        parser.error(f"wheel directory does not exist: {args.wheelhouse}")
    prefix = args.prefix.absolute()
    prefix.mkdir(parents=True)
    venv.EnvBuilder(with_pip=True).create(prefix)
    python = str(prefix / ("Scripts/python.exe" if os.name == "nt" else "bin/python"))
    pip = [python, "-Im", "pip", "--isolated", "--disable-pip-version-check",
           "--no-cache-dir", "--log", str(prefix / "install.log")]
    install = ["install", "--only-binary=:all:", "--no-index", "--no-compile"]
    if args.wheelhouse is not None:
        install.extend(["--find-links", str(args.wheelhouse.resolve())])
    spec = str(wheel) + (f"[{extras}]" if extras else "")
    try:
        subprocess.run([*pip, *install, spec], check=True)
        subprocess.run([*pip, "check"], check=True)
        with (prefix / "installed.txt").open("w") as f:
            subprocess.run([*pip, "freeze"], stdout=f, check=True)
        subprocess.run([python, "-IBc", "import groove; print(groove.__version__, groove.__file__)"],
                       check=True)
    except subprocess.CalledProcessError as error:
        parser.exit(error.returncode, f"Installation failed. Inspect {prefix}/install.log before retrying in a new directory.\n")
    invocation = "& '" + python.replace("'", "''") + "'" if os.name == "nt" else shlex.quote(python)
    print(f"Use {invocation} for Python and set GROOVE_PYTHON to this interpreter for the CLI.")


if __name__ == "__main__":
    main()
