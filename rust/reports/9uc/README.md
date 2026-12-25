# Serial linkage between a point binding and its release action

At `e3c3b949`, a fixed point model can declare contact conversions
and bonds targeting free changes on release. Each header uses
the free change's absolute number and its forward-list number.
Serial declaration order counts a reversible contact with zero
back rate in the reverse table. A one-way contact contributes no
reverse row. Both the bond and the release refer to the same
change even when it follows the pair in the input.

The new test checks four orders with three contact directions at
three cuts each, including the bound and released states, a further
step on the returned stream and a mismatched coupling ID. PBS
360258 and 360262 passed 943 serial and 822 functional checks with
overlap. The [stock panel](../9ud/README.md) covers all six orders.
Population edits in combination with contact conversions remain
outside this exchange path.
