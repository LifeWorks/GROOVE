"""Independent, read-only views of the original 2.2.5 System wire format.

ModelProject holds runnable input files. A System record describes a graph
and may legitimately have no corresponding simulation input.
"""
from __future__ import annotations

from collections import defaultdict
from copy import deepcopy
from dataclasses import dataclass
import json
from math import isfinite
from pathlib import Path
import re
from types import MappingProxyType
from typing import Mapping

_GROUPS = ("molecule_types", "molecule_instances", "interface_types", "interface_instances")


@dataclass(frozen=True)
class Units:
    coords: str = "nm"
    binding_radius: str = "nm"
    D_trans: str = "nm^2/µs"
    D_rot: str = "rad^2/µs"

    def to_dict(self):
        return dict(coords=self.coords, binding_radius=self.binding_radius,
                    diffusion_translation=self.D_trans, diffusion_rotation=self.D_rot)

    @classmethod
    def from_dict(cls, data):
        return cls(data["coords"], data["binding_radius"], data["diffusion_translation"],
                   data["diffusion_rotation"])


@dataclass(frozen=True, eq=False)
class Record:
    _row: dict
    _links: dict

    def __getattr__(self, key):
        if key in self._links:
            return self._links[key]
        if key in self._row:
            return deepcopy(self._row[key])
        raise AttributeError(key)

    def get_name(self) -> str:
        return self._row["name"]

    def to_dict(self) -> dict:
        return deepcopy(self._row)

    def __repr__(self):
        return f"Record({self.get_name()!r})"


class Registry:
    __slots__ = ("_group", "_records")

    def __init__(self, group, rows):
        self._group = group
        self._records = {}
        if not isinstance(rows, list):
            raise ValueError(f"{group} must be a list of records")
        for row in rows:
            name = row["name"]
            if not isinstance(name, str) or not name or name in self._records:
                raise ValueError(f"empty or duplicate name in {group}: {name!r}")
            self._records[name] = Record(row, {})

    def __getattr__(self, key):
        if key == self._group:
            return MappingProxyType(self._records)
        raise AttributeError(key)

    def __iter__(self):
        return iter(self._records.values())

    def __len__(self):
        return len(self._records)

    def __contains__(self, name):
        return name in self._records

    def get(self, name: str) -> Record:
        return self._records[name]

    def to_list(self) -> list:
        return [row.to_dict() for row in self]


def _link(registry, name, field):
    if name is None or name == "unknown":
        return None
    if name not in registry:
        raise ValueError(f"{field} refers to an unknown record {name!r}")
    return registry.get(name)


def _vector(record: Record, name: str):
    values = record._row[name]
    if (not isinstance(values, (tuple, list)) or len(values) != 3 or
            not all(type(v) in (float, int) and isfinite(v) for v in values)):
        raise ValueError(f"invalid {name} for {record.name}")
    return tuple(values)


def _type_name(name):
    # Two self-delimiting molecule names followed by a site index and optional tag.
    rest = name
    pair = []
    for _ in range(2):
        prefix = re.match(r"[a-zA-Z]|[1-9]|0[1-9][0-9]", rest)
        if not prefix:
            raise ValueError(f"invalid interface name {name!r}")
        token = prefix[0]
        rest = rest[len(token):]
        if token.isdigit():
            length = int(token)
            token, rest = rest[:length], rest[length:]
            if len(token) != length or not token.isascii() or not token.isalnum():
                raise ValueError(f"invalid interface name {name!r}")
        pair.append(token)
    index = re.fullmatch(r"([0-9]+)([fb])?", rest)
    if not index:
        raise ValueError(f"invalid interface index in {name!r}")
    return pair[0], pair[1], int(index[1]), index[2]


def _connect(obj):
    owners = {}
    for mol in obj.molecule_instances:
        links = mol._links
        links["molecule_type"] = _link(obj.molecule_types, mol.type, "molecule type")
        for key in ("com", "norm", "ref1", "ref2"):
            links[key] = _vector(mol, key)
        if mol._row.get("original_com") is not None:
            links["original_com"] = _vector(mol, "original_com")
        links["interfaces_neighbors_map"] = {}
        for link in mol.interfaces:
            key = link["interface_name"]
            if key in owners:
                raise ValueError(f"duplicate owner for {key}")
            owners[key] = mol, link["partner_molecule"]

    for kind in obj.interface_types:
        first, second, index, tag = _type_name(kind.name)
        if kind._row.get("this_mol_type") not in (None, first):
            raise ValueError(f"inconsistent parent for {kind.name}")
        kind._links.update(
            this_mol_type_name=first, partner_mol_type_name=second, interface_index=index, tag=tag,
            this_mol_type=_link(obj.molecule_types, first, "interface owner"),
            partner_mol_type=_link(obj.molecule_types, second, "interface partner"),
            partner_interface_type=_link(obj.interface_types, kind.partner_interface_type,
                                         "interface type"))
        for key in ("local_coord", "absolute_coord"):
            if kind._row.get(key) is not None:
                kind._links[key] = _vector(kind, key)

    edges = defaultdict(list)
    for site in obj.interface_instances:
        key = site.name
        if key not in owners:
            raise ValueError(f"missing owner for {key}")
        mol, partner_name = owners.pop(key)
        other = _link(obj.molecule_instances, partner_name, "partner molecule")
        # Owner names may contain underscores. Split only the final numeric suffix.
        stem, sep, index = key.rpartition("_")
        if not sep or not index.isdecimal() or stem != f"{mol.name}_{partner_name}":
            raise ValueError(f"inconsistent interface name {key!r}")
        kind = _link(obj.interface_types, site.type, "interface instance")
        if kind is not None and kind.this_mol_type is not mol.molecule_type:
            raise ValueError(f"inconsistent interface type for {key}")
        site._links.update(absolute_coord=_vector(site, "coord"), this_mol=mol,
                           this_mol_name=mol.name, partner_mol_name=partner_name,
                           interface_index=int(index), interface_type=kind, partner_interface=None)
        mol.interfaces_neighbors_map[site] = other
        if other is not None:
            edges[mol.name, other.name].append(site)
    if owners:
        raise ValueError(f"missing interface records {sorted(owners)}")
    for mol in obj.molecule_instances:
        mol._links["interfaces_neighbors_map"] = MappingProxyType(mol.interfaces_neighbors_map)
    for (a, b), sites in edges.items():
        for site in sites:
            required = site.interface_type and site.interface_type.partner_interface_type
            choices = [other for other in edges.get((b, a), []) if other is not site and
                       (required is None or other.interface_type is required)]
            if len(choices) != 1:
                raise ValueError(f"cannot determine a unique partner for {site.get_name()}")
            site._links["partner_interface"] = choices[0]
    for site in obj.interface_instances:
        other = site.partner_interface
        if other is not None and other.partner_interface is not site:
            raise ValueError(f"nonreciprocal link for {site.get_name()}")


def _unique(items):
    value = {}
    for key, item in items:
        if key in value:
            raise ValueError(f"duplicate JSON field {key!r}")
        value[key] = item
    return value


@dataclass(init=False, frozen=True, repr=False, eq=False)
class SystemRecords:
    """A linked snapshot. Edit a to_dict() copy and call from_dict() to revalidate it."""
    workspace_path: str
    pdb_id: str | None
    units: Units
    molecule_types: Registry
    molecule_instances: Registry
    interface_types: Registry
    interface_instances: Registry

    def __init__(self, workspace_path, pdb_id=None, units=None):
        self._load(dict(metadata=dict(workspace_path=str(workspace_path), pdb_id=pdb_id,
                                     units=(units or Units()).to_dict()),
                        registries={group: [] for group in _GROUPS}))

    def _load(self, data):
        if "metadata" not in data or "registries" not in data:
            raise ValueError("expected ioNERDSS System metadata and registries")
        meta = data["metadata"]
        object.__setattr__(self, "_document", data)
        object.__setattr__(self, "workspace_path", meta["workspace_path"])
        object.__setattr__(self, "pdb_id", meta.get("pdb_id"))
        object.__setattr__(self, "units", Units.from_dict(meta["units"]))
        for name in _GROUPS:
            object.__setattr__(self, name, Registry(name, data["registries"][name]))
        _connect(self)

    @classmethod
    def from_dict(cls, data: Mapping) -> SystemRecords:
        instance = cls.__new__(cls)
        try:
            instance._load(deepcopy(dict(data)))
        except (KeyError, AttributeError, TypeError, OverflowError) as e:
            raise ValueError(f"invalid System record: {e}") from e
        return instance

    @classmethod
    def from_json(cls, filepath: str | Path) -> SystemRecords:
        with Path(filepath).open(encoding="utf-8") as stream:
            return cls.from_dict(json.load(stream, object_pairs_hook=_unique))

    def to_dict(self):
        return deepcopy(self._document)

    def to_json(self, filepath: str | Path):
        text = json.dumps(self._document, allow_nan=False, ensure_ascii=False, indent=2)
        with Path(filepath).open("x", encoding="utf-8") as stream:
            stream.write(text + "\n")

    def validate_system(self):
        # Links and vectors were checked on construction. Registries are immutable.
        return {"errors": [] if self.molecule_types else ["No molecule types defined"],
                "warnings": [] if self.molecule_instances else ["No molecule instances defined"]}

    def get_summary(self):
        counts = {f"{k}_count": len(getattr(self, k)) for k in _GROUPS}
        return dict(workspace_path=self.workspace_path, pdb_id=self.pdb_id, units=self.units.to_dict(),
                    molecule_type_names=[x.name for x in self.molecule_types],
                    interface_type_names=[x.name for x in self.interface_types], **counts)

    @property
    def designed_coordinates(self):
        return {x.name: list(x.original_com) for x in self.molecule_instances
                if x._row.get("original_com") is not None}

    def __repr__(self):
        counts = ", ".join(f"{name}={len(getattr(self, name))}" for name in _GROUPS)
        return f"System(pdb_id={self.pdb_id}, {counts})"
