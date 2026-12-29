from ionerdss import Analyzer
from pathlib import Path
import json

# Set the current directory to the parent of the saved run named "one".
run = Analyzer(Path.cwd()).get_simulation("one")
time, counts = run.get_time_series({"A": 1})
data = {"time": time.tolist(), "counts": counts.tolist(),
        "copies": run.data.copy_numbers["A(c)"].values.tolist()}
print(json.dumps(data, sort_keys=True))
