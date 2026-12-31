# GROOVE 1.0 command and file contract

[User policy](../../../../docs/compatibility-policy.md) · [Actual comparison](../../../tools/stable_contract.py) · [PBS 381623](../jobs/381623.log.txt)

The [recorded fields](interfaces.json) are the parsed result of the public
0.9.0 and development 1.0.0 checks. They include model inventory, summary,
batch fields and the copy number header. The commands used separate directories
and an empty program search path. Both accepted the original
[model snapshot](../../studio09/delivery/python.json), preserved the three
members and returned the same fields after a round trip with a Unicode path.

Missing input, an existing destination, an unrecognized snapshot format
and equal effective replica streams (0 and 4357) returned errors.
`batch status` returned the actual run receipt. The new example command
provided the same input as the historical snapshot. One fixed seed
produced identical [CSV](counts.csv) and twenty byte-identical files
through both installed command paths. The candidate used a debug build
in this preflight. The installed qualification repeats the same readback
against a freshly unpacked release build and its full commit.

The [Python smoke test](../../../python/tests/wheel_smoke.py) checks thirty
public names without forcing optional imports, plus the installed version,
interpreter, model transfer and scientific data. The full provider identity
and optional package checks run in separate installed environments.
