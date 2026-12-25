# Independent owner recovery and contact replay

Place two points at distance 1.01 across the x cut. B catalyzes a
one-way L to H change on A. A starts in H and returns to L at the
next free pass with probability one. Use both ID orders and twelve
seeds per order. Hold one rate at 250 or switch to 190 after step
one. Carry the preceding survival probability across the update.

Use the radial formula in domain_contact.py to replay sixteen
decisions from each trajectory, including its free recovery, both
label totals, the product count, direction and center of mass.
Check whether removing the survival factor would change a decision
after a successful conversion. Require agreement after changing
rank count, rebalancing and continuing in hybrid mode at steps one
and three. Keep the per-step observations and segment digests.
