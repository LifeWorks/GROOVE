# Binding edits on resident soluble and planar point species

Run `domain_dimer_add.pbs` with `RESIDENT_PRODUCTS=1` and
`FAST_RELEASE=0` and again with `FAST_RELEASE=1`. Keep the eight
seeds from the template-addition control. Start the ten particles
and the state transition before adding either product. Append the
mixed AC and planar CD bindings in separate files at step zero.
After four steps, promote release of the original AB product and
change the AC rate. The second job also promotes release on AC
and CD. Require all three classes to form and, in the fast case,
all three to release over the full cohort.

For each seed compare each of five native and serial restart pairs.
Compare the first four steps against a full model and an unsplit
restoration. Import the native and serial origins onto one, two
and four ranks. Cross checkpoints with no change in type count
before and after additions and rate changes. Check every merged
particle, label, bond, type count and class of dimer event. Compare
owner layouts across identical intervals, including two threads
per rank and hierarchical balancing.
