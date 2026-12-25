# Recheck the 9rn original reader at the 9ra revision

Repeat PBS 357867 on `fb8cc61cd59f6414a753d693b56b6892c4dbd545`. Use the
six surviving [9rm](../9rm/README.md) cut exclusions. The earlier 9ri
table included six superseded survival errors. Require successful
reader calls on all 1722 supplied restarts and all 1728 rows including
the original refusals to match [9rn](../9rn/README.md) byte for byte.
Check that the old failure occurred before the first reader call and
preserve its strict exit in 9ra under #427.
