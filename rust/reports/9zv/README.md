# Centered membrane points with connected sweeps

The stock executable in 369584 finished the identical input from [369522](../9zr/README.md) in 166.556 s. The two earlier 45 s limits are insufficient to establish a solver failure. See [log](369584.log.txt) for the SHA-256 inputs and counts. The two free points form a bond at step one, separate on step two and remain free through step ten. [Raw controls](reference.zip) include all ten serial cuts. This is a new confirmed point solver gap, #508. Cluster sweeps for rigid sites alone cannot handle it.
