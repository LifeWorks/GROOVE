"""Resolve a System record once, then optionally project it onto provider objects."""
from __future__ import annotations

from pathlib import Path
from typing import Mapping

from groove import compat
from .system import SystemRecords


def _restore(view: SystemRecords):
    if not compat.installed():
        return view

    from groove.compat import System
    import numpy as np
    from ionerdss.model.components.instances import MoleculeInstance, InterfaceInstance
    from ionerdss.model.components.types import InterfaceType

    def ref(registry, obj):
        return None if obj is None else registry.get(obj.name)

    system = System.from_dict({
        "metadata": view.to_dict()["metadata"],
        "registries": {"molecule_types": view.molecule_types.to_list()},
    })
    for mol in view.molecule_instances:
        vectors = {key: np.array(getattr(mol, key), dtype=float)
                   for key in ("com", "norm", "ref1", "ref2")}
        system.molecule_instances.add(MoleculeInstance(
            name=mol.name, molecule_type=ref(system.molecule_types, mol.molecule_type), **vectors))
    for kind in view.interface_types:
        body = InterfaceType.from_dict({
            **kind.to_dict(), "this_mol_type_name": kind.this_mol_type_name,
            "partner_mol_type_name": kind.partner_mol_type_name, "interface_index": kind.interface_index,
        })
        body.tag = kind.tag
        body.this_mol_type = ref(system.molecule_types, kind.this_mol_type)
        body.partner_mol_type = ref(system.molecule_types, kind.partner_mol_type)
        system.interface_types.add(body)
    for kind in view.interface_types:
        body = system.interface_types.get(kind.name)
        body.partner_interface_type = ref(system.interface_types, kind.partner_interface_type)

    for item in view.interface_instances:
        mol = ref(system.molecule_instances, item.this_mol)
        site = InterfaceInstance(
            absolute_coord=np.array(item.absolute_coord, dtype=float), this_mol=mol,
            this_mol_name=mol.name, partner_mol_name=item.partner_mol_name,
            interface_index=item.interface_index,
            interface_type=ref(system.interface_types, item.interface_type),
            residues=list(getattr(item, "residues", [])), energy=getattr(item, "energy", -1.0))
        system.interface_instances.add(site)
        other = item.this_mol.interfaces_neighbors_map[item]
        mol.interfaces_neighbors_map[site] = ref(system.molecule_instances, other)
    for item in view.interface_instances:
        site = system.interface_instances.get(item.name)
        site.partner_interface = ref(system.interface_instances, item.partner_interface)
    return system


def system_from_dict(data: Mapping):
    """Return a linked record view or the pinned provider's System when installed."""
    return _restore(SystemRecords.from_dict(data))


def load_system(path: str | Path):
    """Read the original System JSON with exact identifiers and coordinates."""
    return _restore(SystemRecords.from_json(path))
