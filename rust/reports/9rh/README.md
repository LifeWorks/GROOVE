# Binding products and state conversions in a single serial file

[349569, 349572 and 349591](receipts.tsv) verified
`4be62d05d1962eb5b1d4d4ba314781b28ed8af45`. The 67 space tests, 918 serial
tests and 799 release tests overlap. 349574 stopped at a system
hold before the driver started. Its [initial](349574.held.txt) and
[final](349574.after.txt) records remain available (#407).

The [adapter](../../src/legacy_contact.rs) assigns a separate forward,
reverse and bound species index to each declaration. A zero-rate
reverse conversion still has a reverse ID. The [tests](../../tests/gui_pairs.rs)
cover a shared observation, two wrong partner fields, and a contact
added to an existing binding model. The [first wider run](../9ri/README.md)
retains two unresolved adapter cases and the numerical issue later
identified in [9rk](../9rk/README.md).
