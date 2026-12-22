# Kodiak 维护前保存与维护后恢复指南

适用于 GROOVE 仓库的 `rust-rewrite` 分支。时间均为美国中部时间（America/Chicago，CST）。

| 时间 | 安排 |
|---|---|
| 2026-12-22 周二 07:00 | 开始收尾，留出时间核对作业、保存结果和备份 |
| 2026-12-22 周二 08:00 | 此前完成保存，停止本次重写的开发和计算 |
| 2026-12-22 周二 09:00 | Baylor 通知的维护开始时间，集群将重启 |
| 2026-12-23 周三 17:00 | 预计维护结束，确认 Kodiak 已恢复服务后再登录 |

维护窗口为 32 小时。07:00 和 08:00 分别是指定的收尾起点和备份截止时间，对应 13:00 和 14:00 UTC。本文件只记录操作步骤，不会自动停止或恢复任务。

## 维护前回归排期

以下为 2026 年 12 月 21 日晚至 22 日早的执行计划。作业号和实际结果以 [STATUS.md](STATUS.md) 为准。维护后从最新恢复点接续，跳过已完成的步骤。

| 芝加哥时间 | 任务 |
|---|---|
| 12 月 21 日 23:00 至午夜 | 核对在跑作业，立即选定一个已提交的求解器版本，通过 PBS 启动首轮综合回归。记录完整提交号、作业号和结果目录。 |
| 12 月 22 日 00:00–03:00 | 核对首轮结果，优先修复失败项，推进剩余功能。每次修改做针对性测试，每阶段做专项回归。每隔 2–3 小时或完成主要模块后安排同版综合回归，复用同一版本已覆盖的作业。 |
| 03:00–04:00 | 更新[功能矩阵](FEATURE_MATRIX.md)，逐项核对 P0–P11 与 [#101](https://github.com/LifeWorks/GROOVE/issues/101)，记录缺口和证据。 |
| 04:00–06:00 | 04:00 冻结候选提交，停止新增功能，执行最终同版综合回归。若必须修复阻塞问题，另记新提交和复测范围。 |
| 06:00–07:00 | 汇总通过、失败和未完成项。记录实际验证版本、日志路径、未解决差异和恢复命令。 |
| 07:00–08:00 | 执行[维护前操作清单](#维护前操作清单)，核对 PBS、更新交接表、备份并核实 `rust-rewrite`，08:00 前暂停。 |

参考 [9cv 回归步骤](TESTING.md#candidate-13921dc)，使用本轮选定的提交并补充后续新增的验证。不同版本的结果分开记录。保留 #208 原始 27/28 判定和独立诊断结果。若排队或运行时间不足，记录未完成项并留待维护后继续，按时收尾。

## 维护后先做这三件事

### 1. 登录 Kodiak，核对本地工作

在登录节点运行以下只读命令。若进入目录失败，先确认工作区已挂载。

```bash
cd /data/fengs/workspace/BioJazz/GROOVE
pwd
git status --short --branch
git log -5 --oneline --decorate
git rev-parse HEAD
head -n 12 rust/STATUS.md
tail -n 30 rust/STATUS.md
qstat -u fengs
```

确认分支为 `rust-rewrite`。对照下方的停机交接表和 [STATUS.md](STATUS.md) 最新恢复点。若提交、分支或未提交文件与预期不同，先保留现场并核对差异，避免直接重置、清理工作区或覆盖本地改动。

如已做 GitHub 备份，可用 `git ls-remote origin refs/heads/rust-rewrite` 核对远端提交。远端分支只包含已推送的提交。单独核对未提交的文件、PBS 结果和模拟存档。

### 2. 核对 PBS 作业，避免重复提交

- 调度器尚未恢复时先等待。连接失败不能说明队列为空。
- 对照交接表逐个核验任务。仍在运行或排队的作业无需重复提交。已离开队列的作业可以尝试用 `qstat -xf 作业号` 查询历史。
- 查看 `target/pbs/<作业号>.bcm11/job.log`、结果表和对应的阶段报告。核对所用提交、运行模式、末尾退出状态和实际断言。诊断脚本返回零也可能同时报告模型差异。
- 对中断或缺少结果的任务，按 [TESTING.md](TESTING.md) 或恢复点里的原命令重跑。先核对依赖作业与输入路径，使用新的输出目录，记录新旧作业号。
- 每次提交前用 `qstat -Q` 和 `pbsnodes -av` 比较获准使用的队列。比较 maggard、craven、capybara、kevlishvili、zeke 的可用节点和积压，无固定优先级。zeke 仅有的可用节点之前两次无法启动作业，再用前先核对。完整构建、MPI、批量验证和性能测试都通过 PBS 运行。

本地临时目录不足时，可从[归档](reports/9ga/raw.zip)查看 9ga 每份作业日志、顶层表和可用的源码清单。318564 归档，318566 在 c92f9e6 核验通过。示例命令如下。

```bash
python3 -B rust/reports/9ga/pack.py 9ga --show domain_planes intervals.tsv
python3 -B rust/reports/9ga/pack.py 9ga --show 318452 job.log | tail -n 12
```

若维护后仅剩 Git，先运行[历史输入核验](TESTING.md#recovering-inputs-and-commands)和
[统计复核](TESTING.md#priority-evidence)。318956 仅用仓库复核 17 个历史作业的证据。
若本轮原始目录仍在但 9cv 目录丢失，可像 318957 一样由 9gb 归档按摘要恢复全部 64 张基线表。
[重建顺序](reports/9gt/README.md)列出重新计算时另需的程序和历史存档。

### 3. 恢复 Codex 工作

在仓库根目录恢复原 Codex 会话，或新开会话并粘贴下面的指令。先确认没有其他会话在推进同一分支。

```text
/goal 继续完成 GROOVE 仓库的 Rust 重写。Kodiak 维护已经结束。

请先读 rust/MAINTENANCE_RECOVERY.md、rust/STATUS.md 最新恢复点、
rust/PLAN.md、rust/FEATURE_MATRIX.md 和相关的 rust/TESTING.md 章节。
核对 Git 分支、提交、未提交改动、PBS 作业和已有测试证据。
保留现有工作，确认中断任务，避免重复提交或覆盖结果。
从最新证据对应的第一项未完成任务继续，逐阶段推进 P0–P11 和 #101。
按计划更新测试、文档和恢复记录，发现新 bug 时逐项创建 GitHub Issue。
所有重计算通过 PBS 提交，按当前资源选择队列，不固定优先级。
#98 和 #102 留到整个 Rust 重写完成后再评估。保留现有默认程序。
每个阶段完成后自动进入下一阶段，只有必须由我决定的问题才暂停。
```

## 停机前交接表

以下为 12 月 22 日的阶段记录，尚未执行最终收尾。停机时更新此表。核对最终文档提交请执行下列命令。第一行和第二行输出的完整哈希应一致，第三行列出最后一次修改求解器的提交。

04:00 CST 冻结 `a83097922c79c07b24170c99dc6419d4c9f94691`。
见[9gc 实时记录](STATUS.md#9gc-维护前最终同版回归)和[作业与输入](reports/9gc/queue.tsv)。
318968 双节点，318969 混合，318971 发行包，318974 Rayon，318983 线程构建。
319003 保留 #208 的原始 27/28。[#246](https://github.com/LifeWorks/GROOVE/issues/246)
记录 Open MPI 退出异常。保留中断作业，按相同版本和参数复测并逐个关联。

```bash
git rev-parse HEAD
git ls-remote --heads origin refs/heads/rust-rewrite
git log -1 --format=%H -- rust/src rust/mpi/src rust/rayon/src rust/hybrid/src
```

| 项目 | 停机前最终记录 |
|---|---|
| 最后核对时间、分支和最后一个求解器提交 | 2026-12-22 03:53 CST，`rust-rewrite`，05504b5 增加平面网格测试导出。上次功能改动 `59ecc369003abc0f2a907ec321ad5c788426f3d7` 通过 [9hn](reports/9hn/README.md)、[9ho](reports/9ho/README.md)、[9hp](reports/9hp/README.md)。318927 离线重放通过。此前 [9hm](reports/9hm/README.md) 的 #241、#242 已修正。24b198b 通过 [9hk](reports/9hk/README.md)、[9hl](reports/9hl/README.md) 点粒子变速。318890 已仅用 Git 归档重放。[9hi 单向变速](reports/9hi/README.md)及 [9hj 并行对照](reports/9hj/README.md)完成。#237、#239、#240 修复，旧版判定保留。 |
| 最近一次同版回归的提交及报告 | [9gb](reports/9gb/README.md) 在 `e3ef77584b45738c9e1bd97c50298064e72bfbf0` 取得全部 242 个终态，318875 核验 [833 份证据](reports/9gb/raw.zip)，[状态](STATUS.md#9gb-维护前第二轮同版回归)。[9ga](reports/9ga/README.md) 已取得 217 个终态，`f9b5e3c25949b6484a99b0d8f18238f28d7f6d5b`，[实际参数](reports/9ga/queue.tsv) 和[状态](STATUS.md#9ga-维护前首轮同版回归)。此前为 [9cv](reports/9cv/README.md) |
| 已完成任务及仍有差异的测试 | [9gs](reports/9gs/README.md) 已复核第二轮 P0–P11 与 #101。318947 通过 Git 独立复核，9hr 的 318937 复核 1,056/1,056。9ga 的 P8 补齐输入后 39/39。发行包续跑 92/92，历史末步摘要 88/92，见 #172 对照。#208 仍为 27/28。保留普通与诊断两组参考结果。 |
| 未完成的 PBS 作业号、输入、依赖、输出路径 | 9ga 见 [STATUS.md](STATUS.md)。[9fp](reports/9fp/README.md) 的 318192 超时。318490 超时。318478 于 03:51:37 CST 达到四小时时限，退出 −29。[9hq](reports/9hq/README.md) 保存并复核 220/352 个有效返回值，保留 132 个缺失值。318966 在 6d68039 复核 9hq、9hr 和 #245 六项测试。[9fz](reports/9fz/README.md) 的 #225、#226 另记。319284 从 Git 重新生成两份目标文件，核对已有的 220 行，见[精确恢复命令](TESTING.md#rebuilding-the-plane-inputs)。原始输出在 target/pbs/作业号.bcm11/。对照 PBS 历史、job.log 和实际输出。 |
| 重要存档、未提交文件及独立备份位置 | 仓库中 rust/reports 和 rust/tests，原始产物位于 target/pbs/作业号.bcm11。最终核对待完成。 |
| 远端分支是否已核对、备份时间 | 03:43 CST 核对 `d0b9ac7ddffe59ea5316c8df2ef0ee3d3c652a5b` 与远端同名分支一致。后续提交和最终远端结果在收尾时再次核对。 |
| 维护后第一项任务及可直接重跑的命令 | 先核对交接表最后的求解器和回归版本。运行 `qstat -u fengs` 和 `head -n 55 rust/STATUS.md`，按最新恢复点复核未完成项。 |

## GitHub 问题与验收范围

2026-12-22 04:15 CST 使用 `gh issue list` 核对到 246 条开放记录。
[中断台账](reports/9gc/attempts/README.md)新增 [#246](https://github.com/LifeWorks/GROOVE/issues/246)
和 [#247](https://github.com/LifeWorks/GROOVE/issues/247)，均开放。319239 保存首次运行的原始输出。
[交接清单](reports/9gu/issue-status.tsv)选出其中 47 条，含 GitHub 状态、
更新时间、与本轮的关系、仓库内证据路径和链接。保留已修复行为在原始版本上的复现记录。
上述 47 条记录与 03:52 的快照一致。保留原始问题，未更改已有 Issue。

| 类别 | 问题和恢复时的判据 |
|---|---|
| P7–P11 | [#101](https://github.com/LifeWorks/GROOVE/issues/101) 仍开放，五项均未勾选。按[验收清单](PLAN.md#issue-101-work-list)逐项核对，保持 P0–P6。P9 只确认所列点模型。 |
| 分布式等效判定 | [#208](https://github.com/LifeWorks/GROOVE/issues/208) 原方案 [9fd](reports/9fd/README.md) 为 27/28。混合平面的 free_R 配对区间下端为 −0.084770368，界限为 −0.08。独立 [9ff](reports/9ff/README.md) 21/21 分开保留。 |
| 旧程序缺少完整轨迹 | [#222](https://github.com/LifeWorks/GROOVE/issues/222) 的高频平面原版回传仍缺。#229、#243 的直接积分差异保留，[9hr 独立积分](reports/9hr/README.md) 1,056/1,056。#232 的球内选择移除缺少完整原版对照，使用 [9ha](reports/9ha/README.md) 的原生和 RX1 结果。 |
| 相遇和几何 | [#80](https://github.com/LifeWorks/GROOVE/issues/80) 混合快速解离 15 个分叉、#87 隔室 3 例、#32 和 #187 的球面间距冲突保留。继续区分 #185 球面反射、#181 和 #183 表面成键、#214 窄盒。 |
| 种群、计数与重启 | #105、#106、#126、#130、#131、#143、#164、#167、#179 和 #194 都保留原程序与诊断版各自的证据。#234 的重复速率表需明确写出阶段。 |
| 已有修正及复验 | #172 的旧存档差异核对到第 400 步。#225、#226 为产物编号和调整顺序。#236、#237、#239 涉及隔室回读、解离位移和关闭创建后的导入。修复前判定与修复后证据分列。 |
| 测试和报告 | #223、#224、#227、#228、#230、#231、#233、#235、#238、#240、#241、#242 由对应测试修正。#244 更正结果归属，复核每张表的实际作业。#245 修正 plane_rows 在超时时误报成功，318478 仍按调度终态 −29。 |
| 重写结束后 | [#98](https://github.com/LifeWorks/GROOVE/issues/98) 和 [#102](https://github.com/LifeWorks/GROOVE/issues/102) 均延期。 |

更新状态时在仓库根目录执行以下只读命令。对新发现的缺陷先查重，再为每个新问题单独建单。

```bash
gh issue view 101 --repo LifeWorks/GROOVE --json state,title,body,updatedAt
gh issue list --repo LifeWorks/GROOVE --state all --limit 500 --json number,state,title,url,updatedAt
```

## 9cv 之后的进度索引

[9gu](reports/9gu/README.md) 在 b76d8dd 固定 265 项对照与 376 张表，318961 已核验历史来源。
[9gt](reports/9gt/README.md) 保存了历史输入和恢复演练。#244 的报告来源已修正。
[9gs](reports/9gs/README.md) 复核第二轮的 P0–P11。先查[功能矩阵](FEATURE_MATRIX.md)
和[各阶段的实际作业号](PRIORITIES.tsv)，再按[复核命令](TESTING.md#priority-evidence)
检查最近一次完整复核。只需 Git 的核验不依赖原 PBS 输出目录。

最新的 [9hq 直接积分](reports/9hq/README.md)和独立质量积分使用不同判据，
[复验步骤](TESTING.md#complete-planar-grids)包含作业参数。上次功能改动为 59ecc36，
随后 05504b5 仅新增测试时导出平面网格。
[最终同版清单](reports/9ga/controls/final_plan.tsv)列出 265 个主作业和依赖，
[专项对照](reports/9ga/controls/final.tsv)预先固定 57 张表，另跑三个线程作业、一次连续重启、三次混合布局和两次归档复核。
检查完整性用 `python3 -B rust/reports/9ga/candidate.py`。
查阅 [9hi](reports/9hi/README.md)、[9hj](reports/9hj/README.md)、[9hk](reports/9hk/README.md)、
[9hl](reports/9hl/README.md)、[9hm](reports/9hm/README.md)、[9hn](reports/9hn/README.md)、
[9ho](reports/9ho/README.md) 和 [9hp](reports/9hp/README.md)，可定位单向反应、
生成移除、解离路径变速的各项串行与分区证据。

- [9ga 同版回归](reports/9ga/README.md)、[9ha 球内增减](reports/9ha/README.md)、[9hb 平面重放](reports/9hb/README.md)、[9hc 双来源](reports/9hc/README.md)、[9hd 种群变速](reports/9hd/README.md)、[9he 位点排序](reports/9he/README.md)、[9hf 隔室变速](reports/9hf/README.md)、[9hg 并行变速](reports/9hg/README.md)、[9hh 解离位移](reports/9hh/README.md)。原始数据可用时按 [TESTING.md](TESTING.md#overnight-regressions) 从 PBS 复验。

- [9cy](reports/9cy/README.md) 存档、[9cz](reports/9cz/README.md) 旧格式、[9da](reports/9da/README.md) 重放、[9db](reports/9db/README.md) 接触计数、[9dc](reports/9dc/README.md) 变速、[9dd](reports/9dd/README.md) 独立生成移除和 [9de](reports/9de/README.md) 动态生成移除已复核。
- [9df](reports/9df/README.md) 联动状态及 [9dg](reports/9dg/README.md) 独立状态的 1,256 个并行段已通过。
- [9dh](reports/9dh/README.md) 和 [9di](reports/9di/README.md) 完成混合存档及末帧读取。
- [9dj](reports/9dj/README.md) 多规则归属及 [9dk](reports/9dk/README.md) 统计通过，保留 A–R 偏差。
- #105、#106、#126、#130、#131、#143 仍有参考差异。
- [9dl–9ec](PLAN.md#issue-101-work-list) 涵盖分布式输出、状态、种群和变速，通过四组独立统计协议。
- [9ed–9eq](STATUS.md#9eq-恢复点) 涵盖刚体、隔室及膜模型。
- [9er](reports/9er/README.md) 和 [9es](reports/9es/README.md) 修复 #192、#193。
- [9et](reports/9et/README.md) 分别隔离 #179 和 #194。
- [9eu](reports/9eu/README.md) 修复 #195–201 的多类杆小容量情形。
- [9ev](reports/9ev/README.md) 核对反射偏移，[9ew](reports/9ew/README.md) 复核 75 组球面簇。
- [9ex](reports/9ex/README.md)、[9ey](reports/9ey/README.md) 解决 #202–205，新增 v43。
- [9ez](reports/9ez/README.md) 复核 190 个确定性运行段。
- [9fa](reports/9fa/README.md) 和 [9fb](reports/9fb/README.md) 验证分布式旋转与重启。
- [9fc](reports/9fc/README.md) 覆盖两类平面反应。
- [9fd](reports/9fd/README.md) 修复 #206 和 #207，#208 仍有一项未通过。
- 317870、317873、317883 的失败结果均已保存。
- [9ff](reports/9ff/README.md) 另取独立样本通过 21 项，保留 9fd 判定。
- [9fe](reports/9fe/README.md) 覆盖分区输出。
- 保留 #164、#167、#179、#181、#183、#185、#187、#191、#194 等参考差异。
- [9fg](reports/9fg/README.md)、[9fh](reports/9fh/README.md) 和 [9fi](reports/9fi/README.md) 覆盖轴向点、换轨、统计和输出。#209、#210 均已修正。
- [9fj](reports/9fj/README.md)、[9fk](reports/9fk/README.md) 和 [9fl](reports/9fl/README.md) 覆盖球内运动、输出、近壁统计和动态粒子。317935、317936 未触发重试，317941、317942 增加低速率组后达到覆盖要求。
- [9fm](reports/9fm/README.md) 覆盖球形容器重启追加，#211 修正复核脚本。

## 维护前操作清单

- [x] 提前把维护时间告知正在工作的主会话。提交前考虑排队、最长运行时间和保存结果所需时间，避免新作业跨过维护开始时间。
- [ ] 07:00 起用 `qstat -u fengs` 核对运行和排队中的任务。确认每个作业的归属，只处理本次重写的任务。对无法按时完成的任务先保存可恢复结果，再按集群指引停止或暂停。记录需要重跑的任务。
- [ ] 保存输入、日志、结果表和校验记录。不要假设临时目录或正在运行的进程会在重启后保留。
- [ ] 更新 [STATUS.md](STATUS.md)、[PLAN.md](PLAN.md) 和上方交接表，记录未解决问题、精确提交、作业号及恢复命令。
- [ ] 检查 Git 差异和未跟踪文件，按授权提交本次重写相关的代码、文档与测试。将重要的未跟踪数据单独备份，不要把整批临时输出加入 Git。
- [ ] 若已授权推送，核对 `origin`，仅备份 `rust-rewrite` 分支。用 `git rev-parse HEAD` 与远端提交核对。保留默认分支，不强制推送。
- [ ] 08:00 前再次核对队列、交接记录及备份。将本指南和最终提交号另存一份到集群外，方便停机期间查阅。

## 如需恢复一条模拟

开发进度通过 Git、阶段报告和作业记录恢复。模拟进度另需匹配的模型文件与检查点。

| 运行模式 | 需要保留的文件 |
|---|---|
| Rust 串行、Rayon、确定性 MPI | 原始 `.inp`、`.mol`、必要的追加输入和 `restart.rsdat`。续跑使用 `-r 路径/restart.rsdat`，不重新指定种子。 |
| Rust 分布式 MPI | 保留整个 `restart-STEP/` 目录，包括 `manifest` 和全部分片。续跑使用 `--distributed 2x1x1 -r 路径/restart-STEP/manifest`。 |
| 旧 C++ 串行模拟 | 保留匹配的重启文本、随机数状态文件及原始模型。先查 [存档兼容范围](CHECKPOINT_MATRIX.md)。 |

恢复后使用新输出目录，核对恢复步数、粒子数量和后续输出。详见 [Rust 使用说明](README.md) 和 [MPI 指南](mpi/README.md)。

## 编写本指南时的进度快照

2026-12-21 11:19 CST，分支 `rust-rewrite`，求解器提交 `40a29b6`。此记录早于停机，维护后不要据此回退版本或直接重复提交作业。

- [9cv](reports/9cv/README.md) 为最近一次同版回归。[9cw](reports/9cw/README.md) 验证了 17 个 GUI 模型和 83 个确定性 MPI 片段。
- [STATUS.md](STATUS.md) 已推进到 9cx，正在核对接触触发的状态转换及跨布局续跑，随后计划推进 O01 串行存档交换。
- [功能矩阵](FEATURE_MATRIX.md) 记录适用范围。[#101](https://github.com/LifeWorks/GROOVE/issues/101) 属于本次重写。[#98](https://github.com/LifeWorks/GROOVE/issues/98) 和 [#102](https://github.com/LifeWorks/GROOVE/issues/102) 留待重写完成后评估。
