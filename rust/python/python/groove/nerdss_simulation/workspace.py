"""Python value conversions for the GROOVE editor."""
from __future__ import annotations

from pathlib import Path
from collections.abc import Mapping
from typing import Any
from groove import _native


def _format(value: Any) -> str:
    if isinstance(value, bool):
        return str(value).lower()
    if hasattr(value, "tolist"):
        value = value.tolist()
    if isinstance(value, (list, tuple)):
        return "[" + ", ".join(map(_format, value)) + "]"
    return str(value)


def _value(text: str):
    if text.startswith("[") and text.endswith("]"):
        try:
            return [float(x) for x in text[1:-1].replace(",", " ").split()]
        except ValueError:
            pass
    return text


def _edits(changes: Mapping):
    for key, value in changes.items():
        if isinstance(value, Mapping):
            for param, item in value.items():
                yield key, param, _format(item)
        else:
            yield None, key, _format(value)


class Workspace:
    def __init__(self, work_dir: str | Path, *, optimized: bool = False):
        root = Path(work_dir).expanduser().resolve()
        root.mkdir(parents=True, exist_ok=True)
        self.work_dir = str(root)
        self.parmfile = "parms.inp"
        self.coordinatefile = "fixCoordinates.pdb"
        self.optimized = optimized

    def _file(self, name: str | Path) -> Path:
        path = Path(name).expanduser()
        return path if path.is_absolute() else Path(self.work_dir) / path

    def modify_inp_file(self, modifications: Mapping, filename: str = "parms.inp",
                        *, output: str | Path | None = None) -> None:
        file = filename if filename not in ("", "parms.inp") else self.parmfile
        _native.edit(self._file(file), list(_edits(modifications)), [], self.optimized,
                     self._file(output) if output is not None else None)
        if output is None:
            self.parmfile = str(file)

    def modify_mol_file(self, mol_name: str, modifications: Mapping,
                        *, output: str | Path | None = None) -> None:
        _native.edit(self._file(mol_name + ".mol"), list(_edits(modifications)), [], self.optimized,
                     self._file(output) if output is not None else None)

    def add_interface_state(self, mol_name: str, interface_name: str, states: list[str]) -> None:
        _native.edit(self._file(mol_name + ".mol"), [], [(interface_name, states)], self.optimized)

    def print_mol_parameters(self, mol_name: str) -> None:
        text = self._file(mol_name + ".mol").read_text()
        print(f"Parameters for molecule '{mol_name}':")
        print(text)

    def print_inp_file(self, file_name: str = "parms.inp") -> None:
        name = file_name if file_name not in ("", "parms.inp") else self.parmfile
        text = self._file(name).read_text()
        self.parmfile = str(name)
        print(text)

    def inventory(self, file: str | Path) -> list[dict]:
        """Return all source locations, including coordinates and repeated state fields."""
        _, fields = _native.inventory(self._file(file))
        return [dict(line=i, section=section, reaction=eq, name=key, value=text)
                for i, section, eq, key, text in fields]

    def pull_parameter_file_information(self, file: str | Path) -> dict:
        _, fields = _native.inventory(self._file(file))
        return {key: _value(value) for _, section, _, key, value in fields
                if section in ("parameters", "boundaries", "molecules")}

    def pull_reaction_information(self, file: str | Path) -> dict:
        reactions, fields = _native.inventory(self._file(file))
        if len(set(reactions)) < len(reactions):
            raise ValueError("repeated reaction equation, use inventory() to see all entries")
        result = {equation: {} for equation in reactions}
        for _, _, equation, key, value in fields:
            if equation is not None:
                result[equation][key] = _value(value)
        return result

    def pull_mol_file_information(self, file: str | Path) -> dict:
        _, fields = _native.inventory(self._file(file))
        result = {}
        for _, section, _, key, value in fields:
            if section == "sites":
                break
            result[key] = _value(value)
        return result
