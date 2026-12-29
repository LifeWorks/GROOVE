import ionerdss as io
import numpy as np
from ionerdss.ode import ReactionStringParser
from ionerdss.gillespie_simulation import simple_gillespie as sg
from ionerdss.ode.system_ode_generator import SimpleReaction,ReactionSystem

case=dict(max_time=.5,y_init=np.array([3,0]),reactant_matrix=np.eye(2,dtype=int),product_matrix=np.eye(2,dtype=int)[::-1],rate_constants=np.array([1.,1.]),volume_corrected=True)
for n in (0,2):
    try:
        sg.run_Gillespie_repeats(n,seed=5,**case)
    except UnboundLocalError as exc:
        print(n,type(exc).__name__,exc)
y,t=sg.run_Gillespie(seed=5,full_update_scheme=True,**case)
print("state",y,"time",t)
try:
    y0,t0=sg.run_Gillespie(**(case | {"y_init":np.array([0,0])}),seed=5,full_update_scheme=True)
    print("absorbing",y0,t0)
except ValueError as exc:
    print(type(exc).__name__,exc)
print(ReactionStringParser().parse_reaction_strings(["A -> B, k1","B -> A, k2"]))
sys=ReactionSystem()
sys.reactions.append(SimpleReaction("A -> B, k1", .5))
conf=io.ODEPipelineConfig(initial_concentrations={"A":1.},t_span=(0.,1.),solver_method="RK45",atol=1e-10,plot_sample_points=21)
from pathlib import Path
t,arr,labels,paths=io.run_ode_pipeline(sys,Path("output"),config=conf)
print(t.shape,arr.shape,labels,paths)
print("max analytic error",np.max(np.abs(arr[:,0]-np.exp(-.5*t))))
