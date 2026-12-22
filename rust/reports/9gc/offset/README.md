# 三张表的逐行复核

[运行前确定的比较](../../9gu/README.md)对 [9gc](../README.md) 仍返回 1。
376 张表中，367 张逐字节相同，6 张按预定规则去掉运行相关字段后相同，
另 3 张变化。与 [9cv](../baseline.tsv) 重合的 62 张表中有 59 张摘要相同。
两套比较都指向以下三张表。[原始输出](strict.txt)和原判据均已保留。

| 测试 | 原对照作业 | 9gc 作业 | 修复前对照 | 修复后对照 | 数据行 | 发生变化 |
|---|---:|---:|---|---|---:|---:|
| competition | 318664 | 318994 | [319304](before_competition.tsv) | [319307](after_competition.tsv) | 24 | 1 |
| concurrent | 318658 | 318989 | [319303](before_concurrent.tsv) | [319306](after_concurrent.tsv) | 32 | 2 |
| crossing | 318669 | 318999 | [319305](before_crossing.tsv) | [319308](after_crossing.tsv) | 24 | 5 |

六次[专项提交](queue.tsv)使用同一脚本 `a83097922c79c07b24170c99dc6419d4c9f94691`、
同一原版程序 316507 和相同输入。[PBS 终态](receipts.tsv)均为 0。
两组求解器分别取 `ba2eccee31ee90d0bb25162891cff50b035375de` 和它的下一次提交
`3bb953ac281d9c388709046b3db796500ab0fd4e`。各对清单只有 `assembly.rs` 和
`sphere.rs` 的摘要不同。前者运行结果逐字节重现原对照，后者逐字节重现 9gc。

[#237](https://github.com/LifeWorks/GROOVE/issues/237) 的[解离位移修正](../../9hh/README.md)
使[这 8 行](changes.tsv)的输出坐标差从约 10⁻⁶ 降至 0，
由 `rounding` 变为 `same`。部分重启方向的坐标判定也由 0 变为 1。
行号从表头后的第 1 行开始。计数、事件、随机数等其余列均相同，另 72 行完全相同。
其中 crossing 有 3 行仍为 [wall-87](https://github.com/LifeWorks/GROOVE/issues/87)。
[319315](../review/verify.log.txt) 在 Git 副本上复核全部 80 对记录。

## 复核步骤

在仓库根目录执行以下三条命令。第一条预期退出 1，输出应与 `strict.txt` 中
退出码行之前的文本一致。后两条应退出 0。专项复核要求原比较仍命中同样三项，
并拒绝额外行、其他字段差异、摘要错配及非预期的原比较结果。

```bash
python3 -B rust/reports/9gu/compare.py 9gc
python3 -B rust/reports/9gc/offset/release_review.py
python3 -B rust/reports/9gc/offset/test_review.py
```

重算完整统计请参阅[最终同版复核](../../../TESTING.md#final-candidate-replay)。
旧的 `target/pbs` 目录不参与上述三条命令。
