"""Verify the numerical and image contents of real desktop exports."""
from pathlib import Path
import csv
import json
import math
import statistics
import struct
import subprocess
import xml.etree.ElementTree as ET

root = Path("example/runs-002")
data = root / "1/DATA"
second = root / "2/DATA"
reader = Path("bin/nerdss-data").resolve()


def cli(*args):
    return subprocess.check_output([reader, *args], text=True).splitlines()


def numeric(rows):
    return [[float(n) for n in r] for r in rows]


def read(path):
    with path.open(newline="") as f:
        rows = list(csv.reader(f))
        return rows[0], rows[1:]


def table(i, name):
    path = root / ("export-%03d" % i)
    meta = json.loads((path/"provenance.json").read_text())
    headers, rows = read(path/(name+".csv"))
    assert meta["rows"] == len(rows) and meta["csv_columns"] == headers[1:]
    if meta["png"]:
        assert meta["svg"]
        graphic = ET.parse(path/(name+".svg")).getroot()
        labels = [e.text for e in graphic.findall(".//{*}text")]
        assert meta["horizontal"] in labels and meta["vertical"] in labels, labels
        assert meta["title"] == graphic.findtext("{*}title")
        png = path/(name+".png")
        w,h = struct.unpack(">II",png.read_bytes()[16:24])
        assert w == int(graphic.attrib["width"]) == meta["width_px"] == 1800
        assert h == int(graphic.attrib["height"]) and h >= 1100
        assert not graphic.findall(".//{*}image")
        projection = graphic.find("{*}g[@id='data']")
        a = projection.attrib
        x1,x2,y1,y2 = (float(a["data-"+k]) for k in ("x-low","x-high","y-low","y-high"))
        left,right,top,bottom = (float(a["data-"+k]) for k in ("left","right","top","bottom"))
        unit = float(a["data-scale"])
        assert unit == meta["horizontal_scale"]
        if meta["data_axis"] == "Time (s)":
            assert unit == 1e6 and meta["horizontal"] == "Time (µs)"
        series = projection.findall("{*}g")
        assert [g.get("data-series") for g in series] == [c["name"] for c in meta["curves"]]
        # The only rounding allowed here is from SVG's 4-place screen coordinates
        # and the renderer's single-precision transform, below 1/1000 logical px.
        for g,c in zip(series,meta["curves"]):
            j = headers.index(c["name"])
            points = g.findall("{*}circle")
            if name == "distribution":
                assert [(float(v.get("data-x")),int(float(v.get("data-y")))) for v in g.findall("{*}g")] == [
                    (float(r[0]),int(r[j])) for r in rows]
                continue
            assert len(points) == len(rows) and len(rows) > 0
            for e,r in zip(points,rows):
                x,y = float(r[0]),float(r[j])
                assert float(e.get("data-x")) == x and float(e.get("data-y")) == y
                yy = math.log10(y) if meta["log10_vertical"] else y
                cx = left+(x*unit-x1)/(x2-x1)*(right-left)
                cy = bottom-(yy-y1)/(y2-y1)*(bottom-top)
                assert abs(cx-float(e.get("cx"))) < .001 and abs(cy-float(e.get("cy"))) < .001
        if name == "ensemble":
            assert series[0].find("{*}g[@data-band='SEM']/{*}polygon") is not None
            assert all(g.find("{*}polyline").get("stroke-dasharray") for g in series[1:])
        if name == "counts":
            # Independently decode the exported PNG. Check a foreground pixel
            # at each projected point in the last (topmost) trace.
            pixels = subprocess.check_output(["convert", png, "-depth","8","rgb:-"])
            color = bytes(meta["curves"][-1]["color"][:3])
            assert len(pixels) == w*h*3
            for p in series[-1].findall("{*}circle"):
                x,y = [round(w/1000*float(p.get(k))) for k in ("cx","cy")]
                assert pixels[3*(y*w+x):3*(y*w+x)+3] == color, (x,y)
    print("Checked", i,name,len(rows),"rows", " ".join(headers[:4]))
    return headers,rows


def main():
    inputs = [d/"copy_numbers_time.dat" for d in (data,second)]
    names,one = read(inputs[0])
    _,two = read(inputs[1])
    title,stats = table(1,"ensemble")
    oracle = list(csv.DictReader(cli("ensemble","--column","A(c)",*inputs)))
    assert len(oracle)==len(stats)==len(one)==len(two)==7
    for row,left,right,ref in zip(stats,one,two,oracle):
        t,mean,sd,sem,n,x,y = map(float,row)
        assert n == 2 and (x,y) == (int(left[1]),int(right[1]))
        assert [t,mean,sd,sem] == [float(ref[k]) for k in ("time_s","mean","sample_sd","sem")]
        assert mean == (x+y)/2 and sd == statistics.stdev((x,y)) and sem == sd/math.sqrt(2)
    assert numeric(table(2,"sum")[1])==[[float(t),int(a)+int(b)] for t,a,b,_ in one]
    assert numeric(table(3,"observables")[1]) == numeric(read(data/"observables_time.dat")[1])
    h = data/"histogram_complexes_time.dat"
    # Each observed bond uses one c and one q on two different molecules.
    # Count whole complexes directly, then check the independent site balances.
    frames = []
    for line in h.read_text().splitlines():
        if line.startswith("Time (s): "):
            frames.append([float(line.split()[-1]),0,0])
        else:
            count, species, size = line.split()
            assert species=="A:" and size in ("1.","2.")
            frames[-1][int(size[:-1])] += int(count)
    assert numeric(table(4,"composition")[1]) == frames
    assert len(frames)==len(one)
    for (t,m,d), (stamp,c,q,bonds) in zip(frames,one):
        assert t==float(stamp) and m+2*d==3
        assert d==int(bonds) and m+d==int(c)==int(q)
    _,sizes=table(5,"sizes")
    assert numeric(sizes)==[[t,2 if d else 1,(m+4*d)/(m+2*d)] for t,m,d in frames]
    assert numeric(sizes)==numeric(list(csv.reader(cli("sizes",h)))[1:])
    assert numeric(table(6,"distribution")[1])==[[1,1],[2,1]]
    tr=data/"transition_matrix_time.dat"
    for i,k,args in [(7,"transitions",["transitions","--matrix"]),(8,"lifetimes",["lifetimes"])]:
        header,rows=table(i,k)
        assert numeric(rows)==numeric(list(csv.reader(cli(*args,"--type","A",tr)))[1:]), k
    assert table(9,"counts")[0]==names
    assert numeric(read(root/"export-009/counts.csv")[1]) == numeric(one[1:5])
    assert table(10,"counts")[0]==names
    assert numeric(read(root/"export-010/counts.csv")[1])==numeric(one)
    print("PASS exact selected and full tables, signed reader, column sum, ensemble, complex and transition analyses")
    print("PASS independent data, coordinate, band, SVG and PNG pixel comparisons")


if __name__=="__main__":
    main()
