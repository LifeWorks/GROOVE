# Stock snapshots before and after competition

Archive steps one and four of the 128 serial controls from 349186.
For every step pair retain the original text restart, GSL state,
printed pose, counts and labels. Keep the exact input shared by all
128 seeds, and require the original output to match the hashes and
comparisons in the 9qj table. Compare recorded occupancies to the
serial sequence and recompute all label counters up to each cut.
Require the archive to replay on its own.

For the next real MPI experiment take the first six seeds per
step-four outcome in ascending seed order, including all six
two-contact Q arrivals, plus six U, six P and six direct Q cases.
Use these same 24 seeds at both steps. Compare the starting frame
with the saved stock data. Use a new regional seed and keep the
original GSL record solely for reproducing the serial reference.
