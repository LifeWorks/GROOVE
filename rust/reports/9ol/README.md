# Initial plane states and conversion history

Solver `f82fa876` assigns a point its own declared initial state in
molecule-list order. A path from U through P to Q can start from
any of those three states. A separately populated state can also
root its own path. Histories stop at the initial state of each ID
when checking elapsed steps, rebuilding observations and reading
a serial continuation. Keep rejection of cyclic paths, converging
parents with different sources and unpopulated disconnected roots.

[348332](348332.log.txt) passed 39 plane controls, including the
initial P anchor, both endpoint orders for a P start, mixed U/P/Q
copies and a separate populated root. The overlapping
[serial](ci/348334.log.txt) and [functional](ci/348336.log.txt)
runs passed 878 and 766 tests. [9om](../9om/README.md) checks
the serial boundary with the original executable.
