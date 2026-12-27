"""Call the immutable 1.4 accuracy programs and export their independent values.

Both programs run their original main function with the original keys first.
The tiny job-local wrapper then calls the same reference functions on the
original stride. No upstream source is edited or installed in the checkout.
"""
import hashlib
import os
import re
import shlex
import subprocess
from runner import RUN

peer = RUN.parent / (os.environ["SERIAL"] + ".bcm11/peer")
sources = RUN / "upstream/run_code_tests"
header = r"""
#define main pinned_main
#include "UPSTREAM"
#undef main
int main(int argc, char** argv) {
    if (argc == 1) return pinned_main(argc,argv);
    gsl_set_error_handler_off();
    W = gsl_integration_workspace_alloc(100000);
    int id = atoi(argv[1]);
    double a=atof(argv[2]), D=atof(argv[3]), k=atof(argv[4]);
"""
body = {
"table": r"""
    double t=atof(argv[5]), step=sqrt(D*t)/50;
    Parameters params;
    params.timeStep=t;
    size_t n=size_lookup(a,D,params,a+7*sqrt(D*t));
    printf("key %d %.17g %.17g %.17g %.17g %zu\n", id, a,D,k,t,n);
    if (std::isfinite(k)) {
        for (size_t i=0;i<n;i+=7) {
            Key p{a,D,k,t,a+i*step,0};
            printf("s %zu %.17g\n",i,refB(p));
        }
    }
    for (size_t i=0;i<n;i+=23)
        for (size_t j=0;j<n;j+=23) {
            Key p{a,D,k,t,a+i*step,a+j*step};
            printf("p %zu %zu %.17g\n",i,j,refPir(p));
        }
""",
"implicit_lipid": r"""
    paramsIL q{};
    q.sigma=a; q.Dtot=D; q.ka=k; q.kb=atof(argv[5]); q.dt=atof(argv[6]);
    q.area=atof(argv[7]); q.Na=atoi(argv[8]); q.Nlipid=atoi(argv[9]);
    Key p{a,D,k,q.dt};
    double X=10*p.X(), lo=refA(p,p.a,X), hi=refA(p,p.Rmax(),X);
    double off=dissociate2D(q);
    int branch{};
    double prob=p_from(p,q.kb/1e6,off,lo,hi,branch);
    printf("%d %.17g %.17g %.17g %.17g %.17g %.17g %d %d %.17g %.17g %.17g %.17g %d\n",
           id,a,D,k,q.kb,q.dt,q.area,q.Na,q.Nlipid,off,4*k*lo,4*k*hi,prob,branch);
"""
}

def gsl(key):
    return shlex.split(subprocess.check_output(["gsl-config", key], text=True))

digests = []
for tag, code in body.items():
    source = sources / (tag+"_2d_accuracy_check.cpp")
    text = source.read_text()
    block = text.split(" keys[][",1)[1].split("= {",1)[1].split("};",1)[0]
    keys = [[v.strip(' "') for v in row.split(",")] for row in re.findall(r"\{([^{}]+)\}", block)]
    assert len(keys) == (9 if tag == "table" else 14)
    wrapper = RUN/(tag+".cpp")
    wrapper.write_text(header.replace("UPSTREAM",str(source)) + code + "\n return panelFailed ? 2 : 0;\n}\n")
    binary = RUN/tag
    subprocess.run(["g++","-std=c++17","-O3","-ffp-contract=off",*gsl("--cflags"),"-I"+str(peer/"include"),
                    str(wrapper),*sorted((peer/"obj/serial").glob("*/*.o")), *gsl("--libs"),"-o",binary],check=True)
    subprocess.run([binary],check=True,timeout=480)
    dest = RUN/(tag+".dat")
    with dest.open("wb") as f:
        for i, key in enumerate(keys):
            args = ["inf" if v == "1.0 / 0.0" else v for v in key]
            subprocess.run([binary, str(i), *args], stdout=f, check=True, timeout=90)
    line=hashlib.sha256(dest.read_bytes()).hexdigest()+"  "+dest.name
    digests.append(line)
    print("PASS",tag,"keys",len(keys),"rows",len(dest.read_text().splitlines()),line)
(RUN/"reference.sha256").write_text("\n".join(digests)+"\n")
