# Point states, release effects and turnover from a serial snapshot

Keep the nine contact layouts, the release cycle, mixed and shared
cases, and five parent models with birth and loss. Use the input
generators of domain_contact, domain_coupled and domain_birth without
changing any reaction. Test native point cuts 1, 3 and 6 at seeds
1, 17 and 123. Start the spatial stream at the same absolute step,
using the same integer seed. Check step ten as the endpoint.

Use a zero-advance four-rank import to inspect the previously active
channel, distance, weight, state and signed counters. Compare direct
one-rank, two hybrid and four rebalancing ranks. Pause a separate
four-rank run and resume it on two hybrid ranks. Require equality
of merged positions, IDs, partners, states, copies, signed labels
and relabeling of histories on every common segment. Verify the
original labels against serial files. Record IDs, actual changes in
the bond set, births, deaths, the allocation cursor, and histories
including source fields after conversion.

These controls test consistency after an intentional change of
stream. Use supported serial text inputs separately for tests of
cross-language exchange.
