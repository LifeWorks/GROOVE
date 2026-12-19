"""Diagnostic for #25. Use only the paired v17 PBS controls and private C++ build."""
from pathlib import Path
import re
import shutil
import subprocess
import sys

root = Path(__file__).resolve().parent


def instrument():
    code = (root / "nerdss.cpp").read_text()
    marker = "restartFileInput.close();"
    assert code.count(marker) == 1
    code = code.replace(marker, marker + """
    if (!membraneObject.hasCompartment || transmissionRxns.size() != 2) return 80;
    std::ifstream extra("transfer.txt");
    std::string name;
    double sigma;
    if (!(extra >> name >> sigma >> membraneObject.droplet.D >> membraneObject.droplet.rho))
        return 81;
    for (auto& rxn : transmissionRxns) {
        if (rxn.reactantMolList.size()!=1 || rxn.productMolList.size()!=1 ||
            rxn.rateList.size()!=1 || !rxn.reactantListNew.empty()) return 82;
        rxn.bindRadius = sigma;
        for (const auto& site : rxn.reactantMolList[0].interfaceList)
            if (site.ifaceName == name) rxn.reactantListNew.push_back(site);
        for (const auto& site : rxn.productMolList[0].interfaceList)
            if (site.ifaceName == name) rxn.productListNew.push_back(site);
        if (rxn.reactantListNew.size()!=1 || rxn.productListNew.size()!=1) return 83;
    }
    """)
    (root / "adapter.cpp").write_text(code)


def fields(src):
    text = (src / "cpp.inp").read_text()
    site, = re.findall(r"clat\((\w+)\)\s*\+\s*compartment\(\)", text)
    # Transmission is the first rule of each control.
    values = [float(re.search(rf"(?m)^\s*{key}\s*=\s*([\d.eE+-]+)", text)[1])
              for key in ("sigma", "compartmentSiteD", "compartmentSiteRho")]
    assert values == [1., 1., .02] and site == "cd1"
    return " ".join(map(str, [site, *values])) + "\n"


def main(exchange):
    out = (root / "reader.tsv").open("w")
    print("case\tstep\toriginal_rc\tconverted_rc\tpaired\tstock_stream", file=out)
    failures = 0
    for line in (exchange / "exchange.tsv").read_text().splitlines()[1:]:
        name, step, status, *_ = line.split()
        if name == "plane" or status != "ok" or step not in ("1", "5"):
            continue
        src = exchange / "source" / name
        data = src / "RESTARTS"
        case = f"{name}-{step}"
        saved = exchange / case / "save"
        rc = []
        paths = []
        for mode, text, rng in (("original", data / f"restart{step}.dat", data / f"rng_state{step}"),
                                ("converted", saved / "restart.dat", saved / "rng_state")):
            dest = root / f"{case}-{mode}"
            dest.mkdir()
            paths.append(dest)
            shutil.copy(text, dest / "restart.dat")
            shutil.copy(rng, dest / "rng_state")
            (dest / "transfer.txt").write_text(fields(src))
            with (dest / "log").open("w") as log:
                rc.append(subprocess.run([root / "reader", "-r", "restart.dat", "-s", "123"],
                                         cwd=dest, stdout=log, stderr=log, timeout=60).returncode)
        streams = [f"RESTARTS/rng_state{i}" for i in range(int(step)+1,11)]
        paired = rc == [0, 0] and all((paths[0]/f).read_bytes() == (paths[1]/f).read_bytes()
            for f in [*streams, "DATA/trajectory.xyz", "DATA/copy_numbers_time.dat", "DATA/event_counters_time.dat"])
        original = paired and all((src/f).read_bytes() == (paths[0]/f).read_bytes() for f in streams)
        print(name, step, *rc, int(paired), int(original), sep="\t", file=out, flush=True)
        failures += int(not original)
    out.close()
    assert len((root / "reader.tsv").read_text().splitlines()) == 33
    assert failures == 0, failures


if sys.argv[1:] == ["instrument"]:
    instrument()
else:
    main(Path(sys.argv[1]))
