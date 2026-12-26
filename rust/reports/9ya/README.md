# Reopen the original explicit-state transfer records

[367991](367991.log.txt) used [025c13d0](queue.tsv) and the unchanged
[archive](../9xy/reference.zip). The [replay](../../pbs/transfer_resume.py)
ran four paths. All [41 output rows](restore.tsv) satisfy the declared
reaction. The [initial failures](../9xy/README.md) remain unchanged.

- Matching P has 11 fresh frames, ten frames starting at the first
  C++ cut with input, and nine starting from the second cut with
  standalone `-r`. All 30 pose records and 27 advanced generator
  states agree with C++. Both imported runs match the fresh Rust
  final coordinates and generator. The state counts follow the
  particle types with P on every particle. In particular, step one
  has two B(P) particles. C++ miscounts one as B(U) (#480).
- The U control has 11 frames, all with one exterior A(U) and one
  interior B(U). The original crosses at step one despite the missing
  state (#479). After this change of trajectory a comparison to the
  original random stream would have no common event order.
- The 34 count differences include repeated suffixes. They remain
  visible in the table. The [independent module](../9xz/README.md)
  exercises different state indices in the two templates.
