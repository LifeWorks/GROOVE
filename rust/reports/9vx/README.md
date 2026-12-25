# Reverse selector diagnostics

[364304](receipts.tsv) used driver `511e5373` and a separate copy
of the 316507 reference. The original C++ binary matched 317103.
The [protocol](protocol.md) separates #130 and #451. Compare with
the unchanged [9vw controls](../9vw/fixed/index.tsv).

* Opening the index-zero gate alone reproduces the original
  result in all [32 rows](index.tsv).
* Selecting the only rate alone reproduces the original result in
  24 of [32 rows](rate.tsv). The differences are confined to index
  one with the product partner listed. With equal rates the four
  physical decisions, positions, event totals and generator states
  match Rust. Only the two contact-first label histories match.
  The two free-first histories retain byC=2 (#453).
* The combined copy emitted [19 rows](partial.tsv) before the
  driver stopped. The job exited 1 (#452). Leave it incomplete.

None of these variants replaces a stock result. Keep the four
[9vu](../9vu/README.md) differences under #449. No C++ source
in the checkout was modified. See [launch](queue.tsv).
