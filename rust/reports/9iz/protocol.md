# Two-site RX1 serial restart

For #287 retain the [9iy](../9iy/protocol.md) box runs with 72
configurations and cuts at updates 2 and 3. First repeat the 317429
diagnostic with only its serial entry point changed to include a
two-site template in RX1 handling. Independently build the tracked
serial target and repeat the standard and diagnostic comparisons.
Apply #105 and #106 only to the temporary diagnostic copy.

Compare the same fresh results and same C++ imports with each frozen
table. Every native split and RX1 reimport must match. Check for the
RX1 record in every returned serial checkpoint. Require agreement on
counts, final printed coordinates and random streams for all diagnostic
returns. Score the standard returns against the unchanged #106
baseline separately. Test an untagged serial cut without changing the
remaining checkpoint or RNG and report its result separately.
