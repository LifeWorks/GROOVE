# Original readers after a shared counter rewrite

PBS [352472](352472.log.txt) passed all 1,504 returns using
`c51f70f9` and the [driver](../../pbs/point_mixed_return.py) at
`c5680fd8`. The two original readers reproduced their uninterrupted
runs at 576 cuts over 2,880 frames. All 352 allowed immediate
rewrites reproduced both original paths over 1,740 frames, including
the single combined count. 39 of those cuts carried at least one
live bond. The other 224 nonterminal cuts have the exact recorded
reason from [9ry](../9ry/README.md).

The original readers also accepted all 576 independent Rust cuts.
Relative to uninterrupted Rust they reproduced 2,314 state frames,
1,156 poses, 2,297 label totals, 2,612 association totals and
1,185 generators. Preserve these differences separately (#126,
#130, #131). No stock input or reader is patched.

```bash
python3 -B rust/reports/9sa/check.py | diff -u rust/reports/9sa/summary.tsv -
```
