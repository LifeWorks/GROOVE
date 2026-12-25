# Reversible binding with point conversions in the same input

Use the box and sphere writers from
[9qw](../9qw/README.md) and verify the actual writer digests in the
317103 log. Keep the same time step and radii. Mix a free conversion
with a disjoint dimer in both orders, change the first conversion to
one-way, change its reverse rate to zero, put it between two dimer
declarations and give the catalyst, reactant or product a binding
partner. Use four seeds per case. Save text and GSL at steps 1 to 10,
including labels and bond pools, before changing the Rust adapter.
This is a reference capture. Keep the original programs' known
state and observable behavior visible.
