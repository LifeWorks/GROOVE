# Isolating the six mixed CD returns

Use the 9vl solver, the four C-on-track and two D-on-track continuations
with nonmatching return fields, and both rate edit orders. The reference
is the archived serial C++ return from step 3. Capture the input and both
output series, including all later reference checkpoints. Compare species
counts, the full XYZ frame and the MT words and cursor separately at each
step 4 through 10. Record molecule IDs starting at zero, the largest
absolute coordinate component difference in nm, the closest free CD
distance and the CD partner list.

Import the common export for step 4 and each preceding C++ checkpoint
for steps 5 through 10. Repeat just that step with the original Rust
configuration, comparing the result to both continuous paths. Preserve
any explicit free-pair overlap rejection. A positional difference alone
does not establish a difference in reaction history. Replay the same
diagnostic from the archived inputs using REPLAY=1 and require all three
tables to match exactly. Keep #442 and #443 distinct from #80.
