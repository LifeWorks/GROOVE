"""Read-only access to GROOVE experiments. All live estimates come from Rust."""
from __future__ import annotations

import json
from os import PathLike
from pathlib import Path
from collections.abc import Sequence
from typing import Any

from ._native import read_experiment, review_experiment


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

    def _checked(self, data: str) -> dict[str, Any]:
        record = json.loads(data)
        if record["id"] != self._id:
            raise ValueError("The experiment changed. Open it again.")
        return record

    def _bundle(self) -> bool:
        return any((self.path / name).exists() for name in ("index.json", "sources.csv", "columns"))

    def _read(self, kind: str, partial: bool = False) -> dict[str, Any]:
        if not self.path.is_dir():
            raise ValueError("Open the experiment or export directory to read results.")
        if (self.path / "experiment.id").is_file():
            record = json.loads(read_experiment(self.path, kind, partial))
        else:
            if self._bundle():
                view = self._checked(read_experiment(self.path, "bundle", False))
                if kind == "comparison":
                    for column in view["columns"]:
                        if column["role"] == "planned":
                            return {k: v for k, v in {**column, "format": "groove-comparison/1"}.items()
                                    if k not in ("primary", "role")}
                    raise ValueError("This export omits the planned column. Open the full study.")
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
        return self._rows(self.compare(partial=partial))

    @staticmethod
    def _rows(record: dict[str, Any]) -> list[dict[str, Any]]:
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

    def columns(self) -> dict[str, Any]:
        """List literal names and roles in file order, or saved order for an export.

        verified_tasks counts live trajectories checked against the plan. For
        exports, zero means that no original count files were opened.
        """
        if self.path.is_file() or (self.path / "experiment.id").is_file():
            return self._checked(read_experiment(self.path, "columns", False))
        saved = self._saved()
        return {
            "format": "groove-experiment-columns/1", "id": self._id,
            "primary": saved["primary"], "complete": saved["complete"],
            "table": "DATA/copy_numbers_time.dat", "verified_tasks": 0,
            "source": "legacy" if saved["format"] == "groove-legacy-review/1" else "export",
            "columns": [{"column": c["column"], "role": c["role"]} for c in saved["columns"]],
        }

    def _saved(self) -> dict[str, Any]:
        if self._bundle():
            return self._checked(read_experiment(self.path, "bundle", False))
        if not (self.path / "comparison.json").is_file():
            raise ValueError("Incomplete export or missing study data. Open the full study or a complete export.")
        c = self.compare()
        if c["column"] != self.plan["column"]:
            raise ValueError("The saved comparison does not match the planned column.")
        # A 1.1 export carries source names, but no segment-to-row map.
        return {
            "format": "groove-legacy-review/1", "id": self._id, "primary": c["column"],
            "complete": True, "selection": {"kind": "exported"}, "analysis": None,
            "rows": c["rows"], "times_s": c["times_s"], "method": c["method"],
            "traces": [], "columns": [{**c, "role": "planned", "primary": c["column"],
                                       "format": "groove-experiment-column/1"}],
        }

    def review(self, columns: Sequence[str] | None = None, *, row: int | None = None,
               time: str | None = None, last: bool = False, partial: bool = False) -> dict[str, Any]:
        """Review count columns in request order. Use at most one saved-row selector.

        Without a list, use the planned column in a study or all stored columns
        in an export. Rows start at one. Time is the original printed seconds
        string. partial=True permits descriptive live results only. No files are
        written and the simulator is never started.
        """
        if type(last) is not bool or type(partial) is not bool:
            raise TypeError("last and partial must be booleans.")
        if sum((row is not None, time is not None, last)) > 1:
            raise ValueError("Choose only one of row, time or last.")
        if row is not None and (type(row) is not int or row < 1):
            raise ValueError("Choose a positive one-based saved row.")
        if time is not None and (not isinstance(time, str) or not time.strip()):
            raise ValueError("Use exact printed seconds as a string.")
        if columns is not None:
            if isinstance(columns, (str, bytes)) or not isinstance(columns, Sequence):
                raise TypeError("Pass a list or tuple of literal column names.")
            columns = list(columns)
            if not columns or any(not isinstance(c, str) or not c.strip() for c in columns):
                raise ValueError("Choose at least one nonempty count column.")
            if len(columns) != len(set(columns)):
                raise ValueError("Repeated count column. Choose each column once.")
        if not self.path.is_dir():
            raise ValueError("A plan has no data. Open the full study or an export.")
        if (self.path / "experiment.id").is_file():
            names = [self.plan["column"]] if columns is None else columns
            return self._checked(review_experiment(self.path, names, partial, row, time, last))

        # A fresh document on every read prevents one selection or caller from
        # changing a later result. Subset the saved observations and estimates
        # together, without touching paths in the original host's receipts.
        saved = self._saved()
        by_name = {c["column"]: c for c in saved["columns"]}
        if columns is not None:
            for name in columns:
                if name not in by_name:
                    raise ValueError(f"{name!r} was not exported. Open the full study to choose other columns.")
            saved["columns"] = [by_name[name] for name in columns]
        if row is None and time is None and not last:
            return saved
        if last:
            if saved["traces"]:
                row = saved["traces"][0]["segments"][-1]["last_row"]
            elif len(saved["rows"]) > 1:
                row = saved["rows"][-1]
            else:
                raise ValueError("The legacy file cannot confirm the last row. Specify row or open the full study.")
            saved["selection"] = {"kind": "last"}
        elif time is not None:
            matches = [r for r, t in zip(saved["rows"], saved["times_s"], strict=True) if time == t]
            if len(matches) != 1:
                raise ValueError("Choose an exact, unique saved time in seconds or specify row.")
            row = matches[0]
            saved["selection"] = {"kind": "time", "time_s": time}
        else:
            saved["selection"] = {"kind": "row", "row": row}
        if row not in saved["rows"]:
            raise ValueError(f"Row {row} was not exported. Open the full study for other rows.")
        i = saved["rows"].index(row)
        saved["rows"] = [row]
        saved["times_s"] = [saved["times_s"][i]]
        for c in saved["columns"]:
            c["rows"], c["times_s"] = saved["rows"], saved["times_s"]
            for g in c["groups"]:
                g["points"] = [g["points"][i]]
                for observation in g["observations"]:
                    observation["counts"] = [observation["counts"][i]]
            slope = c["local_slope"]
            if slope["values"]:
                slope["values"] = [slope["values"][i]]
        return saved

    @staticmethod
    def review_summary(review: dict[str, Any]) -> list[dict[str, Any]]:
        """Flatten a review into one row per selected column, condition and saved sample."""
        return [{**r, "role": c["role"]} for c in review["columns"] for r in Experiment._rows(c)]
