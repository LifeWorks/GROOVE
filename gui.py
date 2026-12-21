from fractions import Fraction
import tkinter as tk
from tkinter import ttk
from tkinter import messagebox
import numpy as np


# Keep the displayed direction and the exported reaction together.
BIND = "Bimolecular Association: (A + B <-> A.B)"
SOURCE = "Zeroth Creation: null -> A"
SINK = "Destruction: A -> null"
COUPLED = "Michaelis-Menten: A + B <-> A.B -> A + C"
CHILD = "Unimolecular Creation: A -> A + B"
CONVERT = "Bimolecular Statechange: A + B(b~U) -> A + B(b~P)"
SWITCH = "Statechange: B(b~U) -> B(b~P)"
REVERSE = "Reversible Bimolecular Statechange: A + B(b~U) <-> A + B(b~P)"
REACTIONS = (BIND, SOURCE, SINK, COUPLED, CHILD, CONVERT, SWITCH, REVERSE)


def state_counts(copies, fractions):
    """Allocate by largest remainder. Keep declaration order for exact ties."""
    total = int(copies)
    parts = []
    for item in fractions.split(","):
        amount, pattern = item.strip().split(maxsplit=1)
        parts.append((Fraction(amount), pattern.strip()))
    if total < 0 or any(f < 0 for f, _ in parts) or sum(f for f, _ in parts) != 1:
        raise ValueError("State fractions must be nonnegative and sum to one.")
    quotas = [total * f for f, _ in parts]
    counts = [int(q) for q in quotas]
    order = sorted(range(len(parts)), key=lambda i: counts[i] - quotas[i])
    for i in order[:total - sum(counts)]:
        counts[i] += 1
    return ",".join(f"{n} {pattern}" for n, (_, pattern) in zip(counts, parts))


def binding_geometry(com1, site1, com2, site2):
    """Compute each site's orientation relative to its own separation vector."""
    def vector(text):
        xyz = np.array([float(v) for v in text.strip().strip("[]").split(",")])
        if xyz.shape != (3,) or not np.all(np.isfinite(xyz)):
            raise ValueError("Each position needs three finite coordinates.")
        return xyz

    def zero(v):
        return np.isclose(np.linalg.norm(v), 0)

    def angle(x, y):
        if zero(x) or zero(y):
            return float("nan")
        cosine = np.dot(x, y) / (np.linalg.norm(x) * np.linalg.norm(y))
        return float(np.arccos(np.clip(cosine, -1., 1.)))

    def orientation(arm, direction):
        plane = np.cross(arm, direction)
        normal = np.array([0., 0., 1.]) if zero(plane) else plane / np.linalg.norm(plane)
        return normal, angle(arm, direction), angle(plane, np.cross(arm, normal))

    c1, p1, c2, p2 = map(vector, (com1, site1, com2, site2))
    delta = p1 - p2
    if zero(delta):
        raise ValueError("The reaction sites must have a nonzero separation.")
    v1, v2 = p1 - c1, p2 - c2
    n1, theta1, phi1 = orientation(v1, delta)
    n2, theta2, phi2 = orientation(v2, -delta)
    omega = float("nan")
    if not zero(v1) and not zero(v2):
        axes = (n1, n2) if np.isnan(phi1) or np.isnan(phi2) else (v1, v2)
        omega = angle(np.cross(delta, axes[0]), np.cross(delta, axes[1]))
    return {"sigma": float(np.linalg.norm(delta)), "norm1": n1.tolist(), "norm2": n2.tolist(),
            "assocAngles": [theta1, theta2, phi1, phi2, omega]}


def gui():
    class Mol:
        def __init__(self, name, sites):
            self.name = name
            self.sites = sites
    
    class Site:
        def __init__(self, name, states = []):
            self.name = name
            self.states = states

    class State:
        def __init__(self, name):
            self.name = name
            
    # Helper function to create labeled entry fields
    def create_labeled_entry_with_hint(parent, label_text, hint_text, row, column, width=50):
        label = tk.Label(parent, text=label_text)
        entry = tk.Entry(parent, width=width)
        label.grid(row=row, column=column, sticky='e')
        entry.grid(row=row, column=column + 1)

        entry.insert(0, hint_text)
        entry.bind("<FocusIn>", lambda event, entry=entry, hint_text=hint_text: on_focus_in(event, entry, hint_text))
        entry.bind("<FocusOut>", lambda event, entry=entry, hint_text=hint_text: on_focus_out(event, entry, hint_text))

        return entry

    def on_focus_in(event, entry, hint_text):
        if entry.get() == hint_text:
            entry.delete(0, tk.END)

    def on_focus_out(event, entry, hint_text):
        if not entry.get():
            entry.insert(0, hint_text)

    def create_labeled_combobox_entry(parent, label_text, options_list, row, column, width=30):
        label = tk.Label(parent, text=label_text)
        combobox = ttk.Combobox(parent, values=options_list, width=width)
        label.grid(row=row, column=column, sticky='e')
        combobox.grid(row=row, column=column + 1)

        return combobox
    
    def create_labeled_combobox_entry_with_callback(parent, label_text, options, row, column, callback, width=30):
        label = tk.Label(parent, text=label_text)
        combobox = ttk.Combobox(parent, values=options, width=width)
        combobox.bind("<<ComboboxSelected>>", callback)
        label.grid(row=row, column=column, sticky="e")
        combobox.grid(row=row, column=column + 1)
        return combobox

    def generate_inp_file():
        with open("parms.inp", "w") as f:
            f.write("start parameters\n")
            f.write(f"    nItr = {nItr_entry.get()}\n")
            f.write(f"    timeStep = {timeStep_entry.get()}\n")
            f.write(f"    timeWrite = {timeWrite_entry.get()}\n")
            f.write(f"    trajWrite = {trajWrite_entry.get()}\n")
            f.write(f"    pdbWrite = {pdbWrite_entry.get()}\n")
            f.write(f"    transitionWrite = {transitionWrite_entry.get()}\n")
            f.write(f"    restartWrite = {restartWrite_entry.get()}\n")
            f.write(f"    checkPoint = {checkPoint_entry.get()}\n")
            f.write(f"    scaleMaxDisplace = {scaleMaxDisplace_entry.get()}\n")
            f.write(f"    overlapSepLimit = {overlapSepLimit_entry.get()}\n")
            f.write(f"    clusterOverlapCheck = {clusterOverlapCheck_entry.get()}\n")
            f.write("end parameters\n\n")

            f.write("start boundaries\n")
            isSphere_value = isSphere_entry.get().strip().lower() == "true"
            if not isSphere_value:
                f.write(f"    WaterBox = {waterBox_entry.get()}\n")
                f.write("    xBCtype = reflect\n")
                f.write("    yBCtype = reflect\n")
                f.write("    zBCtype = reflect\n")
            else:
                f.write("    isSphere = true\n")
                f.write(f"    sphereR  = {sphereR_entry.get()}\n")
            f.write("end boundaries\n\n")

            f.write("start molecules\n")
            for mol_data in added_molecules:
                f.write(f"    {mol_data['name']} : {mol_data['copy_number']}\n")
            f.write("end molecules\n\n")

            f.write("start reactions\n")
            for react_data in reactions:
                f.write(f"{react_data}\n")
            f.write("end reactions\n")
        messagebox.showinfo("File Generated", "The .inp file has been successfully generated.")

    def create_mol_file_from_entries():
        mol_name = mol_name_entry.get().strip()
        check_overlap = checkOverlap_entry.get().lower() == "true"
        count_transition = countTransition_entry.get().lower() == "true"
        transition_matrix_size = int(transitionMatrixSize_entry.get())
        is_implicit_lipid = isImplicitLipid_entry.get().strip().lower() == "true"
        is_lipid = isLipid_entry.get().lower() == "true"
        D = D_entry.get()
        Dr = Dr_entry.get()

        input_str = coords_entry.get()
        sites_list = input_str.split(';')
        sites = []
        coords_formatted = ''
        for site_str in sites_list:
            if ',' not in site_str:
                site_name, site_coord = site_str.strip().split(':')
                x, y, z = site_coord.split()
                coords_formatted += site_name + '\t' + x + '\t' + y + '\t' + z + '\n'
                sites.append(Site(site_name))
            else:
                coord_str, state_str = site_str.split(',')
                coord_str = coord_str.strip()
                state_str = state_str.strip()
                site_name, site_coord = coord_str.split(':')
                x, y, z = site_coord.split()
                coords_formatted += site_name + '\t' + x + '\t' + y + '\t' + z + '\n'
                states = []
                states_str = state_str.split('~')
                for state in states_str:
                    states.append(State(state.strip().upper()))
                sites.append(Site(site_name, states=states)) 


        bonds = [bond.strip() for bond in bonds_entry.get().split(';')]

        file_path = f"{mol_name}.mol"

        mols.append(Mol(mol_name, sites=sites))
        reactant1_entry["values"] = [mol.name for mol in mols]
        reactant2_entry["values"] = [mol.name for mol in mols]
        product1_entry["values"] = [mol.name for mol in mols]
        product2_entry["values"] = [mol.name for mol in mols]

        with open(file_path, "w") as file:
            file.write(f"Name = {mol_name}\n")
            file.write(f"checkOverlap = {check_overlap}\n")
            file.write(f"countTransition = {count_transition}\n")
            file.write(f"transitionMatrixSize = {transition_matrix_size}\n")
            if is_lipid:
                file.write("isLipid = true\n")
            if is_implicit_lipid:
                file.write("isImplicitLipid = true\n")
            file.write(f"D = {D}\n")
            file.write(f"Dr = {Dr}\n")
            file.write("COM    0.0000    0.0000    0.0000\n")

            file.write(f"{coords_formatted}\n")

            file.write("bonds = {}\n".format(len(bonds)))
            for bond in bonds:
                file.write(f"{bond}\n")

            for one_site in sites:
                if one_site.states:
                    all_states_str = f'state={one_site.name}'
                    for one_state in one_site.states:
                        all_states_str += '~' + one_state.name.upper()
                    file.write(f"{all_states_str}\n")

    def read_reaction():
        kind = reaction_type_entry.get()
        if kind not in REACTIONS:
            raise ValueError("Please select a reaction type.")

        def endpoint(molecule, site, state, required, join=False):
            name, site_name = molecule.get().strip(), site.get().strip()
            if not name:
                raise ValueError("Please select each molecule in the reaction.")
            content = site_name
            if state.get().strip():
                content += "~" + state.get().strip()
            if join:
                content += "!1"
            if required.get().strip():
                content += ", " + required.get().strip() + "!*"
            return f"{name}({content})"

        a = (reactant1_entry, reactant1_site, reactant1_state, reactant1_bound_site_requirment)
        b = (reactant2_entry, reactant2_site, reactant2_state, reactant2_bound_site_requirment)
        c = (product1_entry, product1_site, product1_state, product1_bound_site_requirment)
        d = (product2_entry, product2_site, product2_state, product2_bound_site_requirment)
        fields = {}
        if kind in (SOURCE, SINK, SWITCH, CHILD):
            left = "NULL" if kind == SOURCE else endpoint(*a)
            right = "NULL" if kind == SINK else endpoint(*c)
            if kind == CHILD:
                right += " + " + endpoint(*d)
            expression = f"{left} -> {right}"
            fields["rate"] = rate_entry.get().strip()
            if not fields["rate"]:
                raise ValueError("Please enter the reaction rate.")
        else:
            left = endpoint(*a) + " + " + endpoint(*b)
            if kind in (BIND, COUPLED):
                right = endpoint(*a, join=True) + "." + endpoint(*b, join=True)
            else:
                right = endpoint(*c) + " + " + endpoint(*d)
            arrow = "->" if kind == CONVERT else "<->"
            expression = f"{left} {arrow} {right}"
            if onRate3Dka_entry.get().strip():
                on, off = onRate3Dka_entry, offRatekb_entry
                on_key, off_key = "onRate3Dka", "offRatekb"
            elif onRate3DMacro_entry.get().strip():
                on, off = onRate3DMacro_entry, offRateMacro_entry
                on_key, off_key = "onRate3DMacro", "offRateMacro"
            else:
                raise ValueError("Please enter reaction rates (either micro or macro).")
            fields[on_key] = on.get().strip()
            if kind == CONVERT:
                if off.get().strip():
                    raise ValueError("For an off rate, choose Reversible Bimolecular Statechange.")
            else:
                if not off.get().strip():
                    raise ValueError("Please enter the matching off rate.")
                fields[off_key] = off.get().strip()
            kcat = kcat_entry.get().strip()
            coupled = coupledLabel_entry.get().strip()
            if kind == COUPLED and not kcat:
                raise ValueError("Please specify kcat for Michaelis-Menten.")
            if kind == COUPLED and not coupled:
                raise ValueError("Please specify coupled reaction for Michaelis-Menten.")
            if kcat:
                fields["kcat"] = kcat
            geometry = binding_geometry(
                coord_com_reactant1_entry.get(), coord_site_reactant1_entry.get(),
                coord_com_reactant2_entry.get(), coord_site_reactant2_entry.get())
            fields["sigma"] = geometry.pop("sigma")
            for name, control in (("bindRadSameCom", bindRadSameCom_entry),
                                  ("loopCoopFactor", loopCoopFactor_entry),
                                  ("length3Dto2D", length3dto2d_entry)):
                if control.get().strip():
                    fields[name] = control.get().strip()
            fields.update(geometry)
            if exclude_entry.get().strip():
                fields["excludeVolumeBound"] = exclude_entry.get().strip().lower() == "true"

        label = label_entry.get().strip()
        if label:
            fields["rxnLabel"] = label
        if kind not in (SOURCE, SINK, SWITCH) and coupledLabel_entry.get().strip():
            fields["coupledRxnLabel"] = coupledLabel_entry.get().strip()
        return f"    {expression}\n" + "".join(f"    {k} = {v}\n" for k, v in fields.items())

    def add_reaction():
        try:
            text = read_reaction()
        except ValueError as error:
            messagebox.showerror("Error", str(error))
            return
        reactions.append(text)
        messagebox.showinfo("Reaction Added", "Reaction Added.")

    def add_molecule():
        mol_name = mol_name_entry.get().strip()
        copy_num = mol_copy_num_entry.get().strip()
        concentration = mol_concentration_entry.get().strip()

        if not mol_name:
            messagebox.showerror("Error", "Please enter a molecule name.")
            return

        if isImplicitLipid_entry.get().strip().lower() == "true" and added_molecules:
            messagebox.showerror("Error", "Please add the implicit lipid before other mols.")
            return

        if not copy_num and not concentration:
            messagebox.showerror("Error", "Please enter either copy number or concentration.")
            return

        if copy_num and concentration:
            messagebox.showerror("Error", f"Please enter either copy number {copy_num} OR concentration {concentration}, not both.")
            return

        if concentration:
            # Convert concentration to copy number
            isSphere_value = isSphere_entry.get().strip().lower() == "true"
            volume = 0
            if not isSphere_value:
                dimensions_str = waterBox_entry.get().strip()
                dimensions = [int(dim) for dim in dimensions_str.strip("[]").split(",")]
                x, y, z = dimensions
                volume = x * y * z / 1E9 # um3
            else:
                r = int(sphereR_entry.get().strip())
                volume = 4 / 3 * 3.1415927 * r ** 3 / 1E9 # um3
            copy_num = int(float(concentration) / 1000000 * volume /1000000000000000 * 6.02E+23)

        percentage = states_entry.get().strip()
        if percentage:
            try:
                copy_num = state_counts(copy_num, percentage)
            except (ValueError, ZeroDivisionError):
                messagebox.showerror("Error", "Use nonnegative state fractions summing to one, e.g. 0.5 (s~U), 0.5 (s~P).")
                return
        added_molecules.append({"name": mol_name, "copy_number": copy_num})
        molecules_listbox.insert(tk.END, f"{mol_name} : {copy_num}")

        create_mol_file_from_entries()
        messagebox.showinfo("Molecule Added", f"The {mol_name}.mol file has been successfully generated.")

    def update_combobox_options(combobox, options):
        combobox["values"] = options
        combobox.set('')  # Clear the current selection
            
    def update_reaction_site_options(molecule, sites, required, states):
        options = [s.name for m in mols if m.name == molecule.get() for s in m.sites]
        update_combobox_options(sites, options)
        update_combobox_options(required, options)
        update_combobox_options(states, [])

    def update_reaction_state_options(molecule, site, states):
        options = [v.name for m in mols if m.name == molecule.get()
                   for s in m.sites if s.name == site.get() for v in s.states]
        update_combobox_options(states, options)

    def on_reactant1_selected(event):
        update_reaction_site_options(reactant1_entry, reactant1_site,
                                     reactant1_bound_site_requirment, reactant1_state)

    def on_reactant1_site_selected(event):
        update_reaction_state_options(reactant1_entry, reactant1_site, reactant1_state)

    def on_reactant2_selected(event):
        update_reaction_site_options(reactant2_entry, reactant2_site,
                                     reactant2_bound_site_requirment, reactant2_state)

    def on_reactant2_site_selected(event):
        update_reaction_state_options(reactant2_entry, reactant2_site, reactant2_state)

    def on_product1_selected(event):
        update_reaction_site_options(product1_entry, product1_site,
                                     product1_bound_site_requirment, product1_state)

    def on_product1_site_selected(event):
        update_reaction_state_options(product1_entry, product1_site, product1_state)

    def on_product2_selected(event):
        update_reaction_site_options(product2_entry, product2_site,
                                     product2_bound_site_requirment, product2_state)

    def on_product2_site_selected(event):
        update_reaction_state_options(product2_entry, product2_site, product2_state)

    root = tk.Tk()
    root.title("Simulation Parameters")

    # Create a tabbed interface
    tab_parent = ttk.Notebook(root)

    # Parameters tab
    parameters_tab = ttk.Frame(tab_parent)
    tab_parent.add(parameters_tab, text="Parameters")

    nItr_entry = create_labeled_entry_with_hint(parameters_tab, "Enter total iteration (steps):", "1000", 0, 0)
    timeStep_entry = create_labeled_entry_with_hint(parameters_tab, "Enter timeStep (us):", "0.1", 1, 0)
    timeWrite_entry = create_labeled_entry_with_hint(parameters_tab, "Enter how often to write output (steps):", "10", 2, 0)
    trajWrite_entry = create_labeled_entry_with_hint(parameters_tab, "Enter how often to write traj (steps):", "100", 3, 0)
    pdbWrite_entry = create_labeled_entry_with_hint(parameters_tab, "Enter how often to write pdb (steps):", "100", 4, 0)
    transitionWrite_entry = create_labeled_entry_with_hint(parameters_tab, "Enter how often to write transition matrix (steps):", "100", 5, 0)
    restartWrite_entry = create_labeled_entry_with_hint(parameters_tab, "Enter how often to write restart file (steps):", "100", 6, 0)
    checkPoint_entry = create_labeled_entry_with_hint(parameters_tab, "Enter how often to write check points (steps):", "100", 7, 0)
    scaleMaxDisplace_entry = create_labeled_entry_with_hint(parameters_tab, "Enter threshold to reject association (<RMSD>):", "100", 8, 0)
    overlapSepLimit_entry = create_labeled_entry_with_hint(parameters_tab, "Enter threshold for overlap check between COMs (nm):", "0.1", 9, 0)
    clusterOverlapCheck_entry = create_labeled_entry_with_hint(parameters_tab, "Enter whether overlap is checked based on cluster (bool):", "False", 10, 0)


    # Boundaries tab
    boundaries_tab = ttk.Frame(tab_parent)
    tab_parent.add(boundaries_tab, text="Boundaries")

    isSphere_entry = create_labeled_entry_with_hint(boundaries_tab, "Enter if the system is spherical (bool):", "False", 0, 0)
    waterBox_entry = create_labeled_entry_with_hint(boundaries_tab, "Enter the dimensions of the system if it is a box [x,y,z] (nm):", "[100,100,100]", 1, 0)
    sphereR_entry = create_labeled_entry_with_hint(boundaries_tab, "Enter the radius of the sphere if the system is a sphere (nm):", "100", 2, 0)

    # Molecules tab
    molecules_tab = ttk.Frame(tab_parent)
    tab_parent.add(molecules_tab, text="Molecules")
    # Create widgets for Molecules tab
    mol_name_entry = create_labeled_entry_with_hint(molecules_tab, "Enter molecule name:", "", 0, 0)
    mol_copy_num_entry = create_labeled_entry_with_hint(molecules_tab, "Enter copy number:", "", 1, 0)
    mol_concentration_entry = create_labeled_entry_with_hint(molecules_tab, "Enter concentration if copy number is not provided (uM):", "", 2, 0)
    checkOverlap_entry = create_labeled_entry_with_hint(molecules_tab, "Enter boolean value to check overlap for this molecule type:", "True", 3, 0)
    countTransition_entry = create_labeled_entry_with_hint(molecules_tab, "Enter boolean value to track transition matrix for this molecule type::", "True", 4, 0)
    transitionMatrixSize_entry = create_labeled_entry_with_hint(molecules_tab, "Enter transition matrix size for this molecule type, which should be larger than the size of the formed largest complex:", "500", 5, 0)
    isImplicitLipid_entry = create_labeled_entry_with_hint(molecules_tab, "Enter if it is isImplicitLipid (bool):", "False", 6, 0)
    isLipid_entry = create_labeled_entry_with_hint(molecules_tab, "Enter if it is lipid (bool):", "False", 7, 0)
    D_entry = create_labeled_entry_with_hint(molecules_tab, "Enter translational diffusion constants ([Dx,Dy,Dz] (um2/s)):", "[10,10,10]", 8, 0)
    Dr_entry = create_labeled_entry_with_hint(molecules_tab, "Enter rotational diffusion constants ([Drx,Dry,Drz] (rad2/us)):", "[0.1,0.1,0.1]", 9, 0)
    coords_entry = create_labeled_entry_with_hint(molecules_tab, "Enter coords and states of all binding sites, states (one upper letter) are optional (c1: 1 1 1, U~P;c2: 2 2 2; c3: 3 3 3) (nm):", "", 10, 0)
    bonds_entry = create_labeled_entry_with_hint(molecules_tab, "Enter bonds between sites (com c1;com c2;com c3):", "", 11, 0)
    states_entry = create_labeled_entry_with_hint(molecules_tab, "Enter percentage of different initial states (0.8 (sitename~statename1), 0.2 (sitename~statename2)):", "", 12, 0)
    add_mol_button = tk.Button(molecules_tab, text="Add Molecule", command=add_molecule)
    molecules_listbox = tk.Listbox(molecules_tab)

    add_mol_button.grid(row=13, column=0, columnspan=2)
    molecules_listbox.grid(row=14, column=0, columnspan=2)

    # List to store added molecules
    added_molecules = []

    # all the mols in the system
    mols = []

    # Reactions tab
    reactions_tab = ttk.Frame(tab_parent)
    tab_parent.add(reactions_tab, text="Reactions")

    mol_names = [mol.name for mol in mols]
    reactant1_entry = create_labeled_combobox_entry_with_callback(reactions_tab, "Select reactant 1 if it is not creation reaction:", mol_names, 0, 0, on_reactant1_selected, width=10)
    reactant1_site = create_labeled_combobox_entry_with_callback(reactions_tab, "Select reactant 1 site:", [], 0, 2, on_reactant1_site_selected, width=10)
    reactant1_state = create_labeled_combobox_entry(reactions_tab, "Select reactant 1 state (optional):", [], 1, 0, width=10)
    reactant1_bound_site_requirment = create_labeled_combobox_entry(reactions_tab, "Select the site of reactant 1 that needs to be already \nbound for the reaction to occur (optional):", [], 1, 2, width=10)
    reactant2_entry = create_labeled_combobox_entry_with_callback(reactions_tab, "Select reactant 2 if it is not creation reaction:", mol_names, 2, 0, on_reactant2_selected, width=10)
    reactant2_site = create_labeled_combobox_entry_with_callback(reactions_tab, "Select reactant 2 site:", [], 2, 2, on_reactant2_site_selected, width=10)
    reactant2_state = create_labeled_combobox_entry(reactions_tab, "Select reactant 2 state (optional):", [], 3, 0, width=10)
    reactant2_bound_site_requirment = create_labeled_combobox_entry(reactions_tab, "Select the site of reactant2 that needs to be already \nbound for the reaction to occur (optional):", [], 3, 2, width=10)
    product1_entry = create_labeled_combobox_entry_with_callback(reactions_tab, "Select product 1 if it is not bimolecular reaction or destruction reaction:", mol_names, 4, 0, on_product1_selected, width=10)
    product1_site = create_labeled_combobox_entry_with_callback(reactions_tab, "Select product 1 site:", [], 4, 2, on_product1_site_selected, width=10)
    product1_bound_site_requirment = create_labeled_combobox_entry(reactions_tab, "Select the site of product 1 that needs to be already \nbound for the reaction to occur (optional):", [], 5, 0, width=10)
    product1_state = create_labeled_combobox_entry(reactions_tab, "Select product 1 state (optional):", [], 5, 2, width=10)
    product2_entry = create_labeled_combobox_entry_with_callback(reactions_tab, "Select product 2 if it is not bimolecular reaction or destruction reaction:", mol_names, 6, 0, on_product2_selected, width=10)
    product2_site = create_labeled_combobox_entry_with_callback(reactions_tab, "Select product 2 site:", [], 6, 2, on_product2_site_selected, width=10)
    product2_state = create_labeled_combobox_entry(reactions_tab, "Select product 2 state (optional):", [], 7, 0, width=10)
    product2_bound_site_requirment = create_labeled_combobox_entry(reactions_tab, "Select the site of product 2 that needs to be already \nbound for the reaction to occur (optional):", [], 7, 2, width=10)
    coord_com_reactant1_entry = create_labeled_entry_with_hint(reactions_tab, "Enter reactant 1's com coords \nfor bimolecular reaction ([x,y,z](nm)):", "[0,0,0]", 8, 0, width=10)
    coord_site_reactant1_entry = create_labeled_entry_with_hint(reactions_tab, "Enter reactant 1's reaction site coords \nfor bimolecular reaction ([x,y,z](nm)):", "", 8, 2, width=10)
    coord_com_reactant2_entry = create_labeled_entry_with_hint(reactions_tab, "Enter reactant 2's com coords \n(reactant 1 and 2 are in the same coordinate system) ([x,y,z](nm)):", "", 9, 0, width=10)
    coord_site_reactant2_entry = create_labeled_entry_with_hint(reactions_tab, "Enter reactant 2's reaction site coords: ([x,y,z](nm)):", "", 9, 2, width=10)
    onRate3Dka_entry = create_labeled_entry_with_hint(reactions_tab, "Enter microscopic on rate (nm^3 us^-1):", "", 10, 0, width=10)
    offRatekb_entry = create_labeled_entry_with_hint(reactions_tab, "Enter microscopic off rate (s^-1):", "", 10, 2, width=10)
    onRate3DMacro_entry = create_labeled_entry_with_hint(reactions_tab, "Enter macroscopic on rate if micro not provided (uM^-1 s^-1):", "", 11, 0, width=10)
    offRateMacro_entry = create_labeled_entry_with_hint(reactions_tab, "Enter macroscopic off rate if micro not provided (s^-1):", "", 11, 2, width=10)
    rate_entry = create_labeled_entry_with_hint(reactions_tab, "Enter rate for creation / destruction / uni statechange \n/ uni creation (M s^-1 / s^-1 / s^-1 / s^-1):", "", 12, 0, width=10)
    length3dto2d_entry = create_labeled_entry_with_hint(reactions_tab, "Enter length scale to convert 3D rate to 2D rate\n for bimolecular association (nm):", "10", 13, 0, width=10)
    bindRadSameCom_entry = create_labeled_entry_with_hint(reactions_tab, "Enter distance betweeen two reactants to force reaction \nwithinin the same complex for bimolecular association (sigma):", "1.1", 13, 2, width=10)
    loopCoopFactor_entry = create_labeled_entry_with_hint(reactions_tab, "Enter scale factor of rate when closing loops \nfor bimolecular association (ka):", "1", 14, 0, width=10)
    label_entry = create_labeled_entry_with_hint(reactions_tab, "Enter reaction label, used if you want to couple a \ndifferent reaction to this one:", "", 14, 2, width=10)
    coupledLabel_entry = create_labeled_entry_with_hint(reactions_tab, "Enter coupled reaction label, used if you allow \nthe completion of this reaction to cause another reaction:", "", 15, 0, width=10)
    kcat_entry = create_labeled_entry_with_hint(reactions_tab, "Enter rate of the coupled reaction (s^-1):", "", 15, 2, width=10)
    exclude_entry = create_labeled_entry_with_hint(reactions_tab, "Enter if check exclude volume for bound sites:", "False", 16, 0, width=10)
    reaction_type_entry = create_labeled_combobox_entry(reactions_tab, "Select reaction type:", REACTIONS, 17, 0)
    add_reaction_button = tk.Button(reactions_tab, text="Add Reaction", command=add_reaction)
    add_reaction_button.grid(row=18, column=1, pady=10)

    # all reactions added
    reactions = []

    tab_parent.pack(expand=True, fill=tk.BOTH)

    generate_button = tk.Button(root, text="Generate .inp File", command=generate_inp_file)
    generate_button.pack()



    root.mainloop()

def main():
    gui()

if __name__ == "__main__":
    main()
