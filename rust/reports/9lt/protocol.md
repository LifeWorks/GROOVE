# Deterministic workers after template changes

Compare the two-channel 9li compartment and the 9lr five-template
plane against serial Rust. Use seed 123, 17 or 832 for the compartment.
Include directed interface and pre-binding starts and step-one hold
versus slow rates. At step three reopen both channels and release both
resident bonds. Use syn first or alt first and all three 9lr contact
configurations for the plane. Include the distinct and shared bond
labels and seeds 123 and 17, alternating the two rate schedules by
seed. Apply the two edits at step one on the plane.

Compare the complete output trees at each equivalent cut. Chain a
two-rank parent, Rayon immediate save, four-rank local contacts and
two-rank hybrid. Include a continuation from the saved GSL and serial
model file. Require identical native snapshots at the end of a direct
and split run and matching count, label, coordinate and generator
state files for the serial import. These paths preserve the serial
stochastic stream. Independently keep the spatial MPI checks.
