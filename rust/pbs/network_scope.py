"""Remove unrelated channels from existing W09 controls without rate edits."""
import csv
from subprocess import TimeoutExpired
from transfer_site import root, run, cpp, rust
from explicit_rates import prepare


def configure(case):
    d=root/case
    prepare(d,9 if case=="single" else 19, "fast-memcycle" if case=="single" else case)
    path=d/"model.inp"
    coords=d/"coords"
    text=path.read_text()
    lines=coords.read_text().splitlines()
    if case=="single":
        # A and M alone keep the original A-M contact and initial rotation.
        text=text.replace("    B : 1","")
        text=text.split("### A+B")[0]+"### A+M"+text.split("### A+M")[1].split("### B+M")[0]+"end reactions\n"
        lines=[lines[0],lines[2].replace("      3 COM","      2 COM").replace("     3 ","     2 ",1)]
    else:
        # Keep both the anchor and the enzyme-adapter bond. The original
        # switch keeps its inert spectator for identical initial rotations.
        text=text.split("#### AP2 - CLAT")[0]+"### SYN - PIP2"+text.split("### SYN - PIP2")[1]
        if case=="plane":
            text=text.replace("    clat : 1","")
            lines=[lines[0],lines[1],lines[3].replace("      4 COM","      3 COM").replace("     4 ","     3 ",1)]
    assert text.count("->")== (1 if case=="single" else 3)
    coords.write_text("\n".join(lines)+"\n")
    path.write_text(text)
    return d


if __name__ == "__main__":
    args=["-f","model.inp","-s","123","-c","coords"]
    with (root/"scope.tsv").open("w",buffering=1) as f:
        table=csv.writer(f,delimiter="\t",lineterminator="\n")
        table.writerow("case solver exit row time counts".split())
        for case in ("switch","plane","single"):
            d=configure(case)
            for solver,cmd,out in [("cpp",[cpp,*args],"DATA"),("rust",[rust,*args,"--out","rs"],"rs")]:
                try:
                    code=run(d,solver,cmd)
                except TimeoutExpired:
                    code=124
                print(case,solver,code)
                path=d/out/"copy_numbers_time.dat"
                if code or not path.exists():
                    table.writerow([case,solver,code,"-","-","-"])
                    print((d/f"{solver}.log").read_text()[-490:])
                    continue
                with path.open() as src:
                    header,*rows=csv.reader(src)
                print("rows",len(rows))
                for i,r in enumerate(rows):
                    table.writerow([case,solver,code,i,r[0],",".join(r[1:])])
                print("product count", [r[-1] for r in rows])
