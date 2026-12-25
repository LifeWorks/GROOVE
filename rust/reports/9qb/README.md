# Verify the two-route count assignment

[349020](349020.log.txt) passed 48 explicit plane tests. [349022](349022.log.txt)
passed 905 serial tests, including the [19,208 direct assignments](protocol.md)
for the two-route algorithm, the earlier 4,900 cycle assignments
and the large-count example. [349024](349024.log.txt) passed 786
release tests. The suites overlap.

Solver `1fcebf63` searches over a single integer, the number of
points assigned to the alternate route. Each assignment reduces the
first path's exclusive edge counts and raises the second path's by
the same amount. Shared edges remain fixed. A flow calculation
assigns label demands to available visits. If no assignment fits,
the unmet labels and their reachable edges identify a deficit.
Its dependence on the alternative count is linear. Its sign tells
which side of the search interval can still close that deficit.
An unchanged deficit rejects the proposed history.

This commit tests the count calculation before the model compiler
accepts two routes from the same substrate.
