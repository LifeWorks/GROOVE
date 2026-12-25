# Diagnose the four remaining C-on-B reversals

Start from the original and shifted step-nine files in the 9vs planar
archive. Keep the MT stream and release-free state constant and require
the two unmodified returns to reproduce 9vr. Compare all four cases at
both reverse indices. Run the unchanged original 317103 executable
on copies of the checkpoint, independently varying two inputs.

* Extend only C's interface partner list from U to U and P. Keep
  its existing reaction index.
* Use the same forward and reverse rate for C by setting only the
  forward record to the reverse rate 988.19. Leave every other
  rate and the saved encounter unchanged.

Compare state, coordinates at 1e-10 nm, labels, formation and MT
against the archived original return and independent Rust step ten.
Keep the original data and conclusions separate from these
diagnostic-only variants. None is a replacement acceptance result.
