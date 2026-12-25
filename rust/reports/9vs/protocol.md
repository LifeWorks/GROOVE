# Isolate the 9vr first differences

Recreate the 16 differing suffixes from their Git inputs and the
9vr solver. Re-run the original reader from the last agreement
checkpoint with its own MT state. Record site and coordinate
agreement, labels, event count, RNG and the first differing frame.
Use the same 1e-10 nm limit as 9vr. Keep all 9vr results unchanged.

* #448 concerns twelve paused runs with a prior encounter on A and
  the first B. Repeat from the same C++ checkpoint with just the
  single recorded encounter removed. Preserve positions, states,
  labels, rates and MT state byte for byte. Also read the original
  C++ checkpoint into Rust and compare the next step where accepted.
* #449 concerns four reactivated cuts with a nonzero C reverse rate.
  Give A a reversible arrow with zero reverse rate, moving C's
  reverse from serial index zero to one. Compare both Rust controls
  and both C++ returns independently. This tests #130.

These are diagnostic variants only. Keep the original control,
starting inputs and all differing reader results. A successful
diagnostic must not mark 9vr stock agreement as complete.
