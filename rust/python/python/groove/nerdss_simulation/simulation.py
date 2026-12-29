"""Local replica API. All generated streams, launches and receipts use the Rust runner."""
from __future__ import annotations

from concurrent.futures import ThreadPoolExecutor, TimeoutError
import json
import os
from pathlib import Path
import sys
import warnings

from groove import _native
from .executable import _merge_deprecated_nerdss_dir, install_archive, resolve_nerdss_executable
from .workspace import Workspace


class Simulation(Workspace):
    """Manage a project and its fixed, independently reproducible run directories."""

    def install_nerdss(self, install_dir=None, *, nerdss_path=None, archive=None,
                       checksums=None, installer=None, legacy=False) -> Path:
        """Resolve GROOVE or install a local archive. Never fetch or compile implicitly."""
        if nerdss_path is not None:
            if install_dir is not None:
                raise TypeError("choose install_dir or its deprecated alias nerdss_path")
            warnings.warn("use install_dir for the installation directory",
                          DeprecationWarning, stacklevel=2)
            install_dir = nerdss_path
        prefix = Path(install_dir or self.work_dir).expanduser()
        if archive is not None:
            return install_archive(archive, prefix / "GROOVE", checksums=checksums,
                                   installer=installer)
        if legacy:
            return resolve_nerdss_executable(prefix / "NERDSS", legacy=True)
        return resolve_nerdss_executable(default_root=prefix / "GROOVE")

    def _root(self, sim_dir):
        return Path(sim_dir).expanduser().absolute() if sim_dir is not None else self._file("nerdss_output")

    def status(self, sim_dir=None) -> list[dict]:
        return [json.loads(raw) for raw in _native.status(self._root(sim_dir))]

    @staticmethod
    def _check_simulation_exit(returncode, index, sim_subdir, output_log) -> None:
        if returncode == 0:
            return
        try:
            with Path(output_log).open("rb") as source:
                source.seek(max(0, source.seek(0, 2) - 4096))
                tail = source.read().decode(errors="replace").strip()[-2000:] or "(empty log)"
        except OSError:
            tail = "(missing log)"
        raise RuntimeError(f"Simulation {index} exited with code {returncode} in {sim_subdir}.\n"
                           f"Last output from {output_log}\n{tail}")

    def calculate_progress_percentage(self, sim_subdir: str | Path) -> int:
        directory = Path(sim_subdir)
        journal = directory / "run.json"
        record = json.loads(journal.read_text()) if journal.exists() else {}
        if record.get("status") == "completed":
            return 100
        table = directory / "DATA/copy_numbers_time.dat"
        if not table.is_file():
            table = directory / "copy_numbers_time.dat"
        if not table.is_file():
            return 0
        cmd = record.get("command", [])
        filename = cmd[cmd.index("-f") + 1] if "-f" in cmd else self.parmfile
        items = self.pull_parameter_file_information((directory / filename).resolve())
        params = {key.lower(): val for key, val in items.items()}
        steps = int(cmd[cmd.index("--until") + 1]) if "--until" in cmd else int(params["nitr"])
        duration = steps * float(params["timestep"]) * 1e-6
        if duration <= 0:
            return 0
        with table.open("rb") as stream:
            stream.seek(max(0, stream.seek(0, 2) - 65536))
            for row in reversed(stream.read().splitlines()):
                try:
                    return min(100, max(0, int(100 * float(row.split(b",", 1)[0]) / duration)))
                except ValueError:
                    continue
        return 0

    def _launch(self, plan, indices, sim_dir, executable, parallel, jobs, env, verbose, progress):
        root = self._root(sim_dir)
        selected = [1] if indices is None else list(indices)
        if jobs is None:
            available = (len(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity")
                         else os.cpu_count() or 1)
            limit = int(os.environ.get("PBS_NCPUS", available))
            jobs = min(len(selected), available, limit) if parallel else 1
        plan.environment = {str(k): str(v) for k, v in (env or {}).items()}
        exe = resolve_nerdss_executable(executable, default_root=self._file("GROOVE"))
        if verbose:
            print(f"Launching {len(selected)} simulation(s) with {exe} in {root}")
        args = (exe, root, selected, jobs)
        if progress and verbose:
            with ThreadPoolExecutor(max_workers=1) as pool:
                future = pool.submit(plan.run, *args)
                while True:
                    try:
                        lines = future.result(timeout=1)
                        break
                    except TimeoutError:
                        if future.done():
                            lines = future.result()
                            break
                        for index in selected:
                            directory = root / str(index) / (plan.resume or "")
                            if (directory / "run.json").exists():
                                value = self.calculate_progress_percentage(directory)
                                print(f"Simulation {index} {value}%", file=sys.stderr)
        else:
            lines = plan.run(*args)
        records = [json.loads(raw) for raw in lines]
        for row in records:
            directory = Path(row["directory"])
            self._check_simulation_exit(row["exit"], row["index"], directory, directory / row["log"])
            if verbose:
                print(f"Simulation {row['index']} completed. Log {directory / row['log']}")
        return records

    def run_new_simulations(self, sim_indices=None, sim_dir=None, nerdss_path=None,
                            parallel=False, coordinate=False, progress=True, verbose=True,
                            env=None, nerdss_dir=None, *, seed=None, seeds=None,
                            until=None, jobs=None) -> list[dict]:
        """Run one or more indices. Choose a starting seed or one explicit seed per index."""
        path = _merge_deprecated_nerdss_dir(nerdss_path, nerdss_dir, "run_new_simulations")
        plan = _native.Launch()
        plan.input = self._file(self.parmfile)
        if not plan.input.is_file():
            raise FileNotFoundError(plan.input)
        if coordinate:
            plan.coordinates = self._file(self.coordinatefile if coordinate is True else coordinate)
        plan.optimized = self.optimized
        plan.seed, plan.seeds, plan.until = seed, seeds, until
        return self._launch(plan, sim_indices, sim_dir, path, parallel, jobs, env, verbose, progress)

    def run_restart_simulations(self, sim_indices=None, sim_dir=None, nerdss_path=None,
                                restart_from="", restart_sim_name="restart_sim", parallel=False,
                                nerdss_dir=None, *, until=None, jobs=None, env=None, legacy=False,
                                progress=True, verbose=True) -> list[dict]:
        """Start a new segment from a completed replica. Use legacy=True for restart.dat."""
        path = _merge_deprecated_nerdss_dir(nerdss_path, nerdss_dir, "run_restart_simulations")
        plan = _native.Launch()
        plan.resume = restart_sim_name
        plan.prior = restart_from or None
        plan.until = until
        plan.legacy = legacy
        return self._launch(plan, sim_indices, sim_dir, path, parallel, jobs, env, verbose, progress)
