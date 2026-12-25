# Molecule order and the first product-side encounter

Fix A at either -2 or -20 nm, B(U) at zero and C at 2 nm. Keep
the 9ud binding, free reaction and contact conversion unchanged
except for the selected reverse rate. Run unmodified C++ 317103
with ABC and ACB molecule declarations, bcf and cbf reaction
orders (reverse index one or zero for C), both placements, rates
0, 988.19 and 1e7 and seeds 1, 2, 7 and 123. Preserve all 96
inputs, ten restart and random-state pairs each, and six reports.

Compare with the original two matching controls from 9ud for each
reaction order and with a Rust run for each input. Report first
state change, signed contact count, starting separation at the
first cut, free B–C separation below 2 nm while the channel is
active, and the read result at each cut. Base state and binding
status on the saved sites. Keep #126 separate. Label zero-rate
contacts explicitly. Check same-seed, same-order controls before
inferring anything from order. Do not modify either solver to
obtain a matching control.
