# 缺少输出的 319217

[319217](receipts.tsv) 在 maggard 上报告退出 0，PBS 记录的运行时长为 4 秒。
04:37 CST 查询时节点为 n100，run_count 为 1。此后调度历史过期。
[首次汇总日志](../archive/initial_collection.log.txt)显示 319300 无法读取
`target/pbs/319217.bcm11/job.log`，退出 1。复查全部 265 个主作业时，319217 的目录缺失，
其余 264 个日志末行与归档的退出码一致。原因未确认，见 [#248](https://github.com/LifeWorks/GROOVE/issues/248)。
这里保留[原提交参数](queue.tsv)、[五队列记录](decisions.tsv)和[前后作业号](replacements.tsv)。
没有为缺失的运行补造日志。

[319302](../receipts.tsv) 保持相同提交、脚本、输入、核数和时限。
319309 读取其 rigid_sequence.tsv，48 行数据与 [9gu 对照](../../9gu/tables.tsv)相同。
原始日志与表可从[主归档](../raw.zip)提取。用下列命令复核实际来源。

```bash
python3 -B rust/reports/9ga/pack.py 9gc --show 319302 rigid_sequence.tsv | sha256sum
python3 -B rust/reports/9gc/attempts/test_attempts.py
```

复核命令同时检查[另外 41 项中断](../attempts/README.md)。
42 个原始作业和 272 个用于比较的作业合计 314 次提交，另有六个历史版本专项对照、归档和统计复核。
原始调度记录与最终比较分开计数。
