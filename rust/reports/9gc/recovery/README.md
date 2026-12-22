# 仅用 Git 恢复维护前证据

2026-12-22 04:57:01 至 04:58:01 CST，PBS 319317 在 capybara 的 n048
执行[恢复演练](../../../pbs/maintenance_replay.pbs)。
[提交](queue.tsv)固定 `4ce005138506549eaa9eddeec9789c7c4fae8b3b`，
[五队列观测](decisions.tsv)和[终态](receipts.tsv)与求解器作业分列。
在空工作目录从本地 `rust-rewrite` 分支克隆，独立复制 Git 对象，检出固定版本。
复核前后工作区均无 `target` 目录，无未提交变化。整个过程没有重新运行求解器。
[树对象](trees.txt)、[输入摘要](inputs.sha256)和[作业日志](job.log.txt)对应当时的提交。

| 回归 | 求解器 | 主作业 | 归档条目 | 结果表 | 统计判定 |
|---|---|---:|---:|---:|---:|
| [9ga](../../9ga/README.md) | f9b5e3c | 217 | 760 | 329 | 185/186 |
| [9gb](../../9gb/README.md) | e3ef775 | 242 | 833 | 352 | 185/186 |
| [9gc](../README.md) | a830979 | 265 | 903 | 376 | 185/186 |

- 9ga 重读归档校验已保存的区间。9gb 和 9gc 另从 11 张输入表按原协议分别重算九组统计。
  [#208](https://github.com/LifeWorks/GROOVE/issues/208) 保留原始未通过项。
  [#237 的三张变化表](../offset/README.md)继续触发严格比较退出 1，逐行复核通过。
- [9gt](../../9gt/README.md) 恢复 17 个历史作业的 57 个文件，并从 9gb 提取 64 张旧基线表。
  复核 [41 次中断](../attempts/README.md)和 [1 次输出缺失](../absent/README.md)的归属。
  [交接检查](check.py)确认 9 个历史提交及 60 份候选脚本。
  314 次候选提交和 15 次辅助作业均有终态。319317 单独记录。
- 逐项重放 9ha 到 9hr 的离线核对程序。9hl 从归档读取 14,816 份分区文件，
  9hn、9hp 各重读 6,832 份。历史对照保留 9hf 修正前的 1,271/1,272 和
  9hh 修正后的 1,272/1,272。[9hq](../../9hq/README.md) 仍有 132 个高频原版值缺失。
- 17 项工具测试、4 项原比较测试、5 项位移复核测试、5 项中断记录测试和
  6 项完成状态测试共 37 项通过。重建原版平面输入见[另一项演练](../../9hq/recovery/prepare.log.txt)。
  [重放命令](../../../TESTING.md#maintenance-checkout-rehearsal)指定当时的证据提交。

## 另存的交接材料

[调度器通知](scheduler/notices.tsv)保留 318379、318452 和 318478 的原始文本、
摘要和 PBS 终态。超时通知中的秒数与调度记录的 elapsed 字段可能不同，二者均照录。
为避免更改旧版判定，重放后补存的通知和 [50 项 Issue 快照](issue-status.tsv)
与 319317 的输入分开。Issues 的 GitHub 状态及已复验的行为使用不同字段。
[交接说明](../../../MAINTENANCE_RECOVERY.md#github-问题与验收范围)列出处理顺序。

可在当前仓库根目录核对本目录归档，`inputs.sha256` 要在上述固定版本的检出目录中核对。

```bash
(cd rust/reports/9gc/recovery && sha256sum --quiet -c evidence.sha256)
```
