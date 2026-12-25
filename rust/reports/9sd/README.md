# Existing distributed point edits after #412

[353222 and 353231](receipts.tsv) at `a434f77b` reproduced the
[9qv controls](../9qv/README.md) byte for byte. These are 220 segments,
1,448 frames and 1,272 checkpoint rows on 44 origins in box and sphere.
Keep the distributed seeds and five continuations per origin together.

```bash
for file in box sphere box_saved sphere_saved; do
    cmp "rust/reports/9qv/$file.tsv" "rust/reports/9sd/$file.tsv"
done
```
