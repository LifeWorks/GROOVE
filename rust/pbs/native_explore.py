"""Read only GUI captures, exported arrays and unchanged archived inputs."""
import csv
import io
import json
from pathlib import Path
import subprocess

base = Path("series")
screens = Path("screens")
def csv_file(p):
    with p.open(newline="") as s:
        return list(csv.reader(s))

def grid(rows):
    return [[float(x) for x in row] for row in rows[1:]]

def region(name):
    # Decode. Compare just the axis and chart with the pointer parked outside.
    raw = subprocess.check_output(["convert",screens/(name+".png"),"-depth","8","rgb:-"])
    assert len(raw)==1250*810*3
    return b"".join(raw[3*(i*1250+265):3*(i*1250+1220)] for i in range(269,690))

def main():
    assert len(list(Path("collection").glob("*/DATA/copy_numbers_time.dat"))) == 1944
    assert "key esc" in Path("interaction.log").read_text()
    charts = [region(k) for k in ("series","zoom","pan","reset")]
    diff = [sum(u!=v for u,v in zip(a,b)) for a,b in zip(charts,charts[1:]+charts[:1])]
    print("Plot RGB changes for zoom, pan, reset and round trip", diff)
    assert all(diff[0:3]) and diff[3]==0
    assert region("log-positive")!=charts[0]
    p=base/"export-001"
    original=csv_file(base/"box_bind_protein/DATA/copy_numbers_time.dat")
    actual=csv_file(p/"counts.csv")
    assert len(actual)==1002 and actual[0]==original[0] and grid(original)==grid(actual)
    m=json.loads((p/"provenance.json").read_text())
    assert m["rows"]==1001 and m["inclusive_data_range"] is None
    assert [n["name"] for n in m["curves"]]==actual[0][2:]
    lines=subprocess.check_output(["bin/nerdss-data","transitions","--matrix","--type","s","history/transition_matrix_time.dat"],text=True)
    sql=list(csv.reader(io.StringIO(lines)))
    matrix=csv_file(base/"export-002/transitions.csv")
    assert len(matrix)==501 and all(len(row)==501 for row in matrix)
    assert grid(matrix)==grid(sql)
    print("PASS read cancellation, 1944 saved runs, projection and 1001 complete rows after zoom, pan and reset")
    print("PASS 500 x 500 matrix and destination sizes match CLI in full")
if __name__=="__main__":
    main()
