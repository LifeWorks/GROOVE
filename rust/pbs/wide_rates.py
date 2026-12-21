"""Compare the selected rate and reverse tables of a shared conditional product."""
import csv
from itertools import product
import subprocess
from site_switch import cpp, rust, root, exchange
from wide_states import base, extras, template, source, first, frames, pair

cases = ("first", "second", "blocked", "reorder", "reverse", "switch",
         "zero", "held", "near", "limit", "outside")


def prepare(d, n, case):
    names = "cqxyzwv"[:n]
    mol = template + "\n" + "\n".join(extras[:n-2]) + "\n"
    mol += "".join(f"state = {name}~U~P\n" for name in names)
    (d/"A.mol").write_text(mol)
    (d/"coords").write_text(source.with_suffix(".txt").read_text())
    states = dict.fromkeys(names, "U")
    if case not in ("first", "switch", "zero"):
        states["x"] = "P"
    if case == "blocked":
        states["y"] = "P"
    initial = ",".join(f"{site}~{state}" for site,state in states.items())
    header, rest = base.replace("A : 2", f"A : 2({initial})").split(pair)
    geometry = "    sigma =" + rest.split("    sigma =")[1].split("end reactions")[0]
    rates = [1e7,0] if case in ("first","zero") else [0,1e7]
    if case == "zero":
        rates.reverse()
    off = [1e9,1e9]
    if case == "held":
        off = [0,0]
    if case in ("near","limit","outside"):
        off = [2e6,{"near":1.99e6, "limit":2.02e6, "outside":2.020001e6}[case]]
        rates[0] = 1e3
    for i, state in enumerate("UP"):
        guards = ["x~"+state, *[s+"~U" for s in names[3:]]]
        if i and case == "reorder":
            guards.reverse()
        sites = [("c", ","+",".join(guards)), ("q", ",y~U")]
        if i and case == "reverse":
            sites.reverse()
        def clause(j, marker):
            name, gate = sites[j]
            return f"A({name}~U{marker}{gate})"
        header += f"{clause(0,'')} + {clause(1,'')} <-> {clause(0,'!1')}.{clause(1,'!1')}\n"
        header += f"    onRate3Dka = {rates[i]}\n    offRatekb = {off[i]}\n"
        if not i or case == "second":
            header += geometry
    if case == "switch":
        header += "A(x~U,y~U) -> A(x~P,y~U)\n    rate = 1e10\n"
    (d/"model.inp").write_text(header+"end reactions\n")


def run(n, case, seed):
    d = root/f"{n}-{case}-{seed}"
    d.mkdir()
    prepare(d,n,case)
    args = ["-f","model.inp","-s",str(seed),"-c","coords"]
    opts = ["--serial-neighbors"]
    failed = []
    for name, cmd in [("cpp",[cpp,*args]),("rust",[rust,*args,*opts,"--out","rs"])]:
        with (d/(name+".log")).open("w") as log:
            if subprocess.run(cmd, cwd=d, stdout=log, stderr=log, timeout=45).returncode:
                failed.append(name)
    if failed:
        if case=="outside" and "rust" in failed:
            assert "inconsistent release rates" in (d/"rust.log").read_text()
            # The serial population test only runs when a bond exists.
            if "cpp" in failed:
                assert "one off rate value" in (d/"cpp.log").read_text()
            else:
                assert all(v[-1]==0 for v in frames(d/"DATA",n)[1])
            return ["reject", *["-"]*10]
        return ["+".join(failed)+"-failed", *["-"]*10]
    if case == "outside":
        return ["accepted", *["-"]*10]
    left, cc, poses = frames(d/"DATA",n)
    right, rs, xyz = frames(d/"rs",n)
    for v in rs:
        for i in range(n):
            assert sum(v[2*i:2*i+2]) + (v[-1] if i < 2 else 0) == 2
    def trace(arr):
        return "".join(str(row[-1]) for row in arr)
    if case in ("zero","blocked"):
        assert trace(rs)=="0"*11
    if case == "switch":
        assert rs[0][5]==0 and all(x[5]==2 for x in rs[1:])
    rng = next((i for i in range(1,11) if (d/f"RESTARTS/rng_state{i}").read_bytes()[:4996]!=
                (d/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996]),"-")
    split = exchange(d,seed,("-c","coords"),opts,step=1)
    tests = [int(left==right), first(cc,rs),first(poses,xyz),rng,*split]
    return ["same" if tests==[1,"-","-","-",1,1,1] else "different",*tests,
            trace(cc),trace(rs),"".join(str(row[5]) for row in rs)]


with (root/"wide_rates.tsv").open("w") as table:
    writer = csv.writer(table, delimiter="\t", lineterminator="\n")
    writer.writerow("sites case seed result labels counts xyz rng native from_cpp to_cpp cpp_bonds rust_bonds x_active".split())
    passed = 0
    for key in product((4,7),cases,(1,17,123,832)):
        row = run(*key)
        writer.writerow([*key,*row])
        print(*key,*row)
        table.flush()
        passed += row[0] in ("same","reject")
    assert passed == 8*len(cases),passed
