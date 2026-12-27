"""Evaluate the 1.4 release law independently from the archived decimal inputs."""
from decimal import Decimal as D, localcontext
from pathlib import Path
import math
import os

pi = D("3.14159265358979323846264338327950288419716939937510582097494459230781640628620899862")
with localcontext() as ctx:
    ctx.prec = 80
    records = []
    for line in Path(os.environ["GROOVE_LIPID_VALUES"]).read_text().splitlines():
        index, a, d, ka, off, dt, area, na, nl, cpp, high, low, raw, branch = map(D, line.split())
        b = 2*(area/pi/max(na, nl)+a*a).sqrt()
        z = 1-(a/b)**2
        inv_rate = 1/ka+(4*(b/a).ln()/z**2-2/z-1)/(8*pi*d)
        kb = off / D(1000000)
        x = dt*kb/(ka*inv_rate)
        release = 1-(-x).exp() if kb >= D("1e-15") else D(0)
        selected = high if not kb else min(high, max(low, release*ka/kb))
        difference = abs(selected-raw)/high
        records.append((int(index),str(release),str(selected),str(difference)))
        if index == 6:
            print("Exponent",x,"release",release)
            direct = 1-math.exp(-float(x))
            stable = -math.expm1(-float(x))
            print("Direct",format(direct,'.17g'),"stable",format(stable,'.17g'),"reference",cpp)
            print("Selected area",selected,"pinned",raw,"normalized error",difference)
            assert branch == 1 and float(cpp) == direct
            assert abs(D(stable)-release) < D("1e-25")
            assert abs(D(direct)-release) > D("4e-17")
        print("Release check", index, "branch",branch,"relative to unblocked",format(difference,".6e"))
    assert len(records)==14 and [i for i,_,_,e in records if D(e)>D("1e-8")] == [6]
    Path(os.environ["GROOVE_DECIMAL"]).write_text("".join(" ".join(map(str,row))+"\n" for row in records))
