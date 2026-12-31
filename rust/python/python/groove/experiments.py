"""Read-only access to GROOVE experiments. All live estimates come from Rust."""
from __future__ import annotations

import json
from os import PathLike
from pathlib import Path
from typing import Any

from ._native import read_experiment


class Experiment:
    """Open a frozen plan file, an experiment folder or an exported comparison.

    A plan alone has no results. Use status() to refresh a run, compare() for
    the complete record and summary() for rows ready for a notebook table.
    Times are printed seconds, keyed by the original one-based row number.
    """

    def __init__(self, path: str | PathLike[str]):
        self.path = Path(path).resolve(strict=True)
        self._plan = read_experiment(self.path, "plan", False)
        self._id = json.loads(self._plan)["id"]

    @property
    def plan(self) -> dict[str, Any]:
        """A detached copy of the validated frozen plan, including source text."""
        return json.loads(self._plan)

    def _read(self, kind: str, partial: bool = False) -> dict[str, Any]:
        if not self.path.is_dir():
            raise ValueError("Open the experiment or export directory to read results.")
        if (self.path / "experiment.id").is_file():
            record = json.loads(read_experiment(self.path, kind, partial))
        else:
            record = json.loads((self.path / f"{kind}.json").read_text(encoding="utf-8"))
        if (not isinstance(record, dict) or record.get("format") != f"groove-{kind}/1"
                or record.get("id") != self._id):
            raise ValueError(f"The {kind} format or plan ID does not match this experiment.")
        return record

    def status(self) -> dict[str, Any]:
        """Return the live or exported status, including every recorded attempt."""
        return self._read("status")

    def compare(self, *, partial: bool = False) -> dict[str, Any]:
        """Read the Rust comparison. Explicit partial results omit contrasts."""
        record = self._read("comparison", partial)
        if not partial and record.get("complete") is not True:
            raise ValueError("Incomplete experiment. Request partial=True for descriptive data.")
        return record

    def summary(self, *, partial: bool = False) -> list[dict[str, Any]]:
        """Return the summary.csv columns with numeric estimates and None for gaps.

        Use compare() for exclusions, raw counts, source files and local slopes.
        Empty groups have no estimates, just as in the Rust report.
        """
        record = self.compare(partial=partial)
        rows = []
        for group in record["groups"]:
            if not group["n"] and not group["points"]:
                continue
            for row, time, point in zip(record["rows"], record["times_s"], group["points"], strict=True):
                rows.append({
                    "condition": group["name"], "parameters": group["parameters"],
                    "baseline": record["baseline"], "row": row, "time_s": time,
                    "column": record["column"], "planned": group["planned"],
                    "completed": group["completed"], "n": group["n"], **point,
                })
        return rows
