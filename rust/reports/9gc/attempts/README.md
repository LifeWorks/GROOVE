# 9gc 中断记录

04:00 CST 冻结的求解器和运行脚本均为 `a83097922c79c07b24170c99dc6419d4c9f94691`。
[原始提交](queue.tsv)、[PBS 终态](receipts.tsv)和[五队列观测](decisions.tsv)
保存中断的 40 个主作业和 1 个混合作业。`4a5c0e8` 保留最初提交的 257 个主作业。
[复跑映射](replacements.tsv)以原作业号和新作业号关联两次运行。
主表对应[各测试的实际比较作业](../queue.tsv)，混合另见[相应清单](../hybrid/queue.tsv)。

- [#246](https://github.com/LifeWorks/GROOVE/issues/246) 涉及 318977、318988、318998、319001、319008。
  Open MPI 报告进程未正常退出。318998 三份旋转表均有 8,192 行，摘要相同，
  未完成区间判定。319234 沿用原脚本通过 17/17。
- [#247](https://github.com/LifeWorks/GROOVE/issues/247) 涉及 35 个主作业和 318969。
  04:05 至 04:06，18 个作业报告 Python 命令超时退出 1，17 个退出 124，另一个退出 137。
  04:05 采样时主表中有 139 个运行作业。原因待查。04:12 起每批重做 4 个中断项，
  最后单独提交 319298。每次重新比较队列，保留原提交、脚本、输入参数、核数和时限。
- 319003 已完成原始统计，#208 仍为 27/28。独立横向比较由 318988 中断后重做，
  319233 为 21/21。所有已完成的统计及模型判定继续使用原测试结果。

## 已保存的材料

319239 在 `f9ed2fdf8a98fd668d04ed55740d8296e8174fa4` 读取中断目录。
[文件索引](files.tsv)列出 41 份日志、29 张顶层表、44 份摘要、双节点分配和硬件信息，
共 116 个条目、45,132,484 字节。[归档](raw.zip)按内容存入 100 份数据。
未完成的表只用于定位中断。PBS 的 elapsed 值按原样保留，
例如 318968 的 elapsed 为零，started 和 ended 相差 346 秒。
[归档作业记录](../archive/receipts.tsv)与求解器作业分开保存。

在仓库根目录可单独查阅原日志。将最后一个参数改为索引中的文件名，可核对同一作业的部分输出。

```bash
python3 -B - 318998 job.log <<'PY'
import csv, hashlib, sys, zipfile
from pathlib import Path
root = Path("rust/reports/9gc/attempts")
job, name = sys.argv[1:]
with (root/"files.tsv").open() as table:
    entry, = [r for r in csv.DictReader(table, delimiter="\t")
              if r["job"] == job and r["file"] == name]
with zipfile.ZipFile(root/"raw.zip") as archive:
    content = archive.read("data/"+entry["sha256"])
assert hashlib.sha256(content).hexdigest() == entry["sha256"]
sys.stdout.buffer.write(content)
PY
```

完整核验通过 [interrupted.pbs](../../../pbs/interrupted.pbs) 读取 Git 归档。
按[恢复步骤](../../../TESTING.md#interrupted-regression-jobs)选择可用队列，
使用 `VERIFY=1` 并指定含所有终态的提交。

## 汇总时发现的另一项缺失

[319217](../absent/README.md) 的退出码为 0，未找到日志和表，因此单独保留。
319301 只核对上面的 41 项。319313 从 Git 读取 41 次中断和这次缺失，
[复核全部 42 对记录](../archive/verify_attempts.log.txt)。
加上[最终采用的 272 次运行](../README.md)，冻结版本累计提交 314 次。
归档、历史版本专项比较和统计复核见[辅助作业记录](../scheduling/support.tsv)。
