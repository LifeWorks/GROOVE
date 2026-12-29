"""Restore the records written by ioNERDSS 2.2.5 without patching external classes."""
from __future__ import annotations

from collections import defaultdict
import json
from pathlib import Path
from typing import Mapping

import numpy as np
from ionerdss.model.components.instances import MoleculeInstance, InterfaceInstance
from ionerdss.model.components.interface_naming import parse_interface_name
from ionerdss.model.components.types import InterfaceType
from groove.compat import System


def _link(registry, name, field):
    if name is None or name == "unknown":
        return None
    if name not in registry:
        raise ValueError(f"{field} refers to an unknown record {name!r}")
    return registry.get(name)


def _vector(record, name):
    result = np.array(record[name], dtype=float)
    if result.shape != (3,) or not np.isfinite(result).all():
        raise ValueError(f"invalid {name} for {record['name']}")
    return result


def system_from_dict(data: Mapping) -> System:
    """Rebuild a System.to_dict() value. No caller-owned value is modified."""
    records = data["registries"]
    system = System.from_dict({
        "metadata": data["metadata"],
        "registries": {"molecule_types": records["molecule_types"]},
    })
    owners = {}
    for row in records["molecule_instances"]:
        mol = MoleculeInstance(
            name=row["name"], com=_vector(row, "com"), norm=_vector(row, "norm"),
            ref1=_vector(row, "ref1"), ref2=_vector(row, "ref2"),
            molecule_type=_link(system.molecule_types, row["type"], "molecule type"))
        system.molecule_instances.add(mol)
        for link in row["interfaces"]:
            key = link["interface_name"]
            if key in owners:
                raise ValueError(f"duplicate owner for {key}")
            owners[key] = mol, link["partner_molecule"]

    for row in records["interface_types"]:
        parsed = parse_interface_name(row["name"])
        body = InterfaceType.from_dict({
            **row, "this_mol_type_name": parsed.this_mol,
            "partner_mol_type_name": parsed.partner_mol, "interface_index": parsed.index,
        })
        body.tag = parsed.tag
        if row.get("this_mol_type") not in (None, parsed.this_mol):
            raise ValueError(f"inconsistent parent for {row['name']}")
        body.this_mol_type = _link(system.molecule_types, parsed.this_mol, "interface owner")
        body.partner_mol_type = _link(system.molecule_types, parsed.partner_mol, "interface partner")
        system.interface_types.add(body)
    for row in records["interface_types"]:
        entry = system.interface_types.get(row["name"])
        entry.partner_interface_type = _link(
            system.interface_types, row["partner_interface_type"], "interface type")

    edges = defaultdict(list)
    for row in records["interface_instances"]:
        key = row["name"]
        if key not in owners:
            raise ValueError(f"missing owner for {key}")
        mol, partner_name = owners.pop(key)
        other = _link(system.molecule_instances, partner_name, "partner molecule")
        # The names themselves can contain underscores. Match the full
        # serialized owner before reading the index at the opposite end.
        stem, sep, index = key.rpartition("_")
        if not sep or not index.isdecimal() or stem != f"{mol.name}_{partner_name}":
            raise ValueError(f"inconsistent interface name {key!r}")
        kind = _link(system.interface_types, row["type"], "interface instance")
        if kind is not None and kind.this_mol_type is not mol.molecule_type:
            raise ValueError(f"inconsistent interface type for {key}")
        site = InterfaceInstance(
            absolute_coord=_vector(row, "coord"), this_mol=mol, this_mol_name=mol.name,
            partner_mol_name=partner_name, interface_index=int(index), interface_type=kind,
            residues=list(row.get("residues", [])), energy=row.get("energy", -1.0))
        system.interface_instances.add(site)
        mol.interfaces_neighbors_map[site] = other
        if other is not None:
            edges[mol.name, other.name].append(site)
    if owners:
        raise ValueError(f"missing interface records {sorted(owners)}")
    for (a, b), sites in edges.items():
        for site in sites:
            reverse = edges.get((b, a), [])
            required = site.interface_type and site.interface_type.partner_interface_type
            choices = [other for other in reverse if other is not site and
                       (required is None or other.interface_type is required)]
            if len(choices) != 1:
                raise ValueError(f"cannot determine a unique partner for {site.get_name()}")
            site.partner_interface = choices[0]
    for site in system.interface_instances:
        other = site.partner_interface
        if other is not None and other.partner_interface is not site:
            raise ValueError(f"nonreciprocal link for {site.get_name()}")
    return system


def load_system(path: str | Path) -> System:
    """Read the original System JSON with exact identifiers and coordinates."""
    with Path(path).open(encoding="utf-8") as stream:
        return system_from_dict(json.load(stream))
