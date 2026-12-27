"""Inventory only. Execution is assessed separately from physical agreement."""
from runner import RUST, CPP, CASES, invoke
from lipid_models import inputs, matrix, mode, args

for case,files in [("back_sphere",inputs(True,True,False)),("back_box",inputs(False,True,False)),
                   ("lipid_first",inputs(True,False,True)),("matrix",matrix())]:
    for solver,exe,flags in (("cpp",CPP,[]),("rust",RUST,mode)):
        tag=solver+"_"+case
        try:
            path=invoke(tag,exe,*flags,*(args[:4] if case=="matrix" else args),inputs=files)
            count=(path/"DATA/copy_numbers_time.dat").read_text().splitlines()
            print("EXECUTED",tag,count[0],count[1],count[-1])
        except (OSError,AssertionError) as e:
            log=(CASES/tag/"run.log").read_text(errors="replace").splitlines()
            print("REVIEW",tag,(log[-1] if log else str(e))[-218:].replace("\0","?"))
print("Inventory finished")
