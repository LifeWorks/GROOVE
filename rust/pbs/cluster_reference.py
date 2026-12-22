"""Reflect every moving surface group in the job-local #185 control."""
from hashlib import sha256
from pathlib import Path
import sys

src = Path(sys.argv[1])/"src/trajectory_functions/sweep_separation_complex_rot_memtest_cluster_sphere.cpp"
assert sha256(src.read_bytes()).hexdigest()=="f38938a2e4382be4dd3295788dc8853968b28ece74b5ddad944d809fb6c60883"
text = src.read_text()
next_step = "        if (ns < nStep - 1) {"
assert text.count(next_step)==1
src.write_text(text.replace(next_step,"""        // The driver reflects only the first body after the sweep.
        // Include the moving partners, also when pair fallback moved them.
        std::vector<bool> reflected(complexList.size(),false);
        for (int j=0; j<pairList.size(); ++j) {
            for (int side=0; side<2; ++side) {
                int k = side == 0 ? pairList[j].k1 : pairList[j].k2;
                auto initial = movestatOrig[2*j+side];
                if (reflected[k] || !complexList[k].OnSurface ||
                    (initial != TrajStatus::none && initial != TrajStatus::canBeResampled))
                    continue;
                reflect_complex_rad_rot(membraneObject,complexList[k],moleculeList,RS3Dinput,false);
                reflected[k] = true;
            }
        }

""" +next_step))
