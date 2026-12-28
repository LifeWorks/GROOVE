# GROOVE Rust 重写验收报告

## 0.3.0 正式版验收 · 2026-12-28 UTC

**原定 C++ 功能范围的验收继续有效。** [迁移判断指南](FEATURE_PARITY_AUDIT.md)说明模型组合、历史文件与并行模式的限制。[上游核对](reports/9agk/upstream-refs.txt)覆盖原版 `8159fc90`、优化版 1.3 和 1.4 的分支头。0.3.0 沿用 1.4 的已审查范围。原版 [P0–P11 与 #101](reports/9aca/README.md)及[96 份输入](reports/9va/inputs.tsv)的完整清单沿用原始记录。

| 证据 | 版本与结果 |
|---|---|
| [功能、科学与并行检查](reports/9agi/README.md) | 求解器 [2d0def16](https://github.com/LifeWorks/GROOVE/commit/2d0def1663029a685d517b34128f9b92e81082f1) 通过 1,075 项默认测试、63 项扩展测试和 16 项可选搜索测试。13 组兼容性、33 项导入、17 项交换、独立数值、续跑与并行检查通过。 |
| [同机单核测量](reports/9agj/README.md) | PBS 377057 的平面、球面和催化中位用时为 1.0686、0.7263 和 4.5495 秒。相对 0.2.0 分别节省 45.63%、44.57% 和 68.58%。与同核优化版 C++ 相比，用时分别少 5.95%、13.02% 和 0.86%。结论限于这三例。 |
| [打包和验证](reports/9agk/README.md) | [666a5f32](https://github.com/LifeWorks/GROOVE/commit/666a5f326b9992c4dff231b829eb34122cac1f21) 更新版本号和打包流程，求解器源码不变。377070–377074 全部通过。新二进制摘要随构建改变，解压后的发行程序单独复现了 42 个文件。1,075 项默认测试在打包提交上重新通过。 |
| [正式分发](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.0) | [发布说明](releases/v0.3.0.md)提供两个 Linux x86-64 二进制包、离线并行源码包和[校验值](reports/9agk/SHA256SUMS)。[证据提交](https://github.com/LifeWorks/GROOVE/commit/2eb0e27808c6dcd52a7c8593ef2466eee571b7d7)与发布标签的区别仅涉及文档。 |

下文按版本保留旧结论。特别是旧版性能与当时的合并状态仅描述各自的历史截点。

## 0.2.0 正式版验收 · 2026-12-27 UTC

**在登记范围内通过。** GROOVE 保留原有默认配置，增加 `--nerdss-1.4`。仓库所有者已批准将 `rust-rewrite` 快进合入 `main` 并发布 [v0.2.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.2.0)。见[发布说明](releases/v0.2.0.md)及[分发校验值](reports/9adx/SHA256SUMS)。

三个包保留打包提交 `eccdb633` 的文件名。发布标签包含后续计时、审计和文档更新，Rust 求解器源码与构建清单保持一致。
本文后半部分保留原 0.1.0 的验收与合并记录。

| 标识 | 对应证据 |
|---|---|
| 上游开发版 | [NERDSS 64827a11](https://github.com/JohnsonBiophysicsLab/NERDSS/commit/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41)　[远端引用](reports/9adw/upstream-refs.txt)与[历史清单](reports/9acl/README.md) |
| 验收源码 | [eccdb633ed0b7a7b124c8da425595e59d02984ee](https://github.com/LifeWorks/GROOVE/commit/eccdb633ed0b7a7b124c8da425595e59d02984ee)　[可执行文件摘要](reports/9adw/376267.binaries.sha256) |
| 计时驱动与验收记录 | [96f2ac27](https://github.com/LifeWorks/GROOVE/commit/96f2ac27b4bcc26e44c8689d4d50dcba60eceb4b) 修正等待计时。[fb985a5e](https://github.com/LifeWorks/GROOVE/commit/fb985a5e9a69681275497b104e63ba7cac72a089) 收录同版结果。求解器源码与候选相同。 |
| 审计工具 | [a31db872](https://github.com/LifeWorks/GROOVE/commit/a31db872c20f71150a56e7cafc6e182d43f8cec6) 修正 [#636](reports/maintenance/register-020.md)，逐项核对 31 个已验证组的原始关闭证据。 |

### 覆盖与验收结论

[审查登记](UPSTREAM_TRACKING.tsv)覆盖从旧版基线到该截点的 415 个提交和 184 个整合点，其中有 75 个合并的 PR。43 组中 31 组增量验证通过、7 组有证据沿用已有实现、4 组记录上游特有实现或资料、1 组依既定范围保留。没有待判定组。上述数字仅用于定位审查范围。完整的旧版 P0–P11 和 #101 验收沿用下文的历史证据。

* **使用范围**　新增坐标格式、分子文件查找、输出周期、多状态直方图、数值选项、双向接触状态变化、隐式脂质、环与簇处理、隔室、球面、原生和外部续跑、MPI 快照与分表。逐项限制见[兼容性指南](UPSTREAM_COMPATIBILITY.md)。
* **构建与运行**　[376268](reports/9adx/README.md) 在导出源码和空 Cargo 目录下通过 1,046 项测试，63 项按默认清单忽略。安装、文档、格式与 Clippy 通过。第 17 步切分后续至 39 步的原生存档与连续运行逐字节一致。
* **功能与并行**　[376267](reports/9adw/README.md) 的 13 组全部通过，包括原版 11 个模型的 33 条导入路径、17 项存档交换和匹配的 9 个输入拒绝对照。相同催化模型的串行、Rayon、确定性 MPI、混合版本生成的 14 个文件全部相同。分布式 MPI 核对归属、全局输出与续跑。分区随机流按原并行约定解释。
* **物理判据**　可逆自由状态平衡在 0.25 ± 0.06 内。两种催化几何的产物比例在 1/6 ± 0.04 内。球面三聚体的 900 个坐标在边界内，六项位点总数守恒。静止创建保留 1,000 个 A，生成 36,234 个 B，满足 5 nm 排斥距离。[376269](reports/9adw/376269.log.txt) 显式执行独立数值检查，2,712 个平面表值最大误差小于 2.65e-9，14 个面积对照的最大归一化误差为 2.882e-9。
* **分发**　[376270–376273](reports/9adx/README.md) 覆盖两个二进制包、离线并行源码包和可选 rsmpi 的 Open MPI 检查。两个包内的串行程序与安装、功能和计时验证的程序摘要相同。原始包位于 Kodiak 的 `target/post-rewrite/eccdb633ed0b/`，Git 仓库保存[校验值](reports/9adx/SHA256SUMS)和重建说明。
* **失败记录**　[开发与复验索引](reports/9adw/history.md)逐项列出 95 份 PBS 记录中 34 次非零退出及后续结果。[首轮 376255](reports/9adt/README.md) 为 11/13。#633 的隔室排斥缺省值、#634 的两种导出格式已在 [376263 和 376264](reports/9adv/README.md) 修复并复测，再由第二版整体验收。#635 的计时偏差通过原二进制复测解决。[先前数据](reports/9ady/README.md)均保留。

### 代表性单核实测

[376277](reports/9adz/README.md) 在同一台 AMD EPYC 7662 的 CPU 0 上串行运行每个程序。使用相同输入、种子和物理步数，C++ 为 `-O3 -ffp-contract=off`，Rust 为 release 优化级别 3。下表为预热后交替运行三次的进程耗时中位数，单位秒。最后一列大于 1 表示 Rust 耗时更长。

| 模型 | 更新步数 | 上游 C++ 1.4 | Rust 0.1.0 | Rust 0.2.0 启用 1.4 | Rust 0.2.0 / 上游 |
|---|---:|---:|---:|---:|---:|
| 平面可逆结合 | 2,000 | 1.205 | 2.585 | 1.978 | 1.64× |
| 球面 Gag | 1,000 | 0.838 | 4.044 | 1.314 | 1.57× |
| 中心催化 | 12,000 | 4.603 | 不支持 | 14.495 | 3.15× |

相对旧 Rust 默认设置，新版 1.4 配置在前两例分别节省 23.47% 和 67.50% 的时间。相对本轮优化前的 Rust 1.4 实现，平面和催化分别节省 24.15% 和 5.05%，球面中位数多用 1.49%，测量区间有重叠。三例都比优化版 C++ 慢。后续如有实际吞吐需求，优先调查催化的候选搜索和概率计算。此处结论仅适用于测量环境和模型。

### 后续维护

本轮 #581–#636 中 30 个 Rust 问题、13 个验证问题和 10 项功能已完成。[最后一次回读](reports/maintenance/upstream-020-final.txt)覆盖 635 条记录，20 条开放，没有交付阻因。保留三项原版差异，[#608](https://github.com/LifeWorks/GROOVE/issues/608) 的外部坐标、[#615](https://github.com/LifeWorks/GROOVE/issues/615) 的搜索半径和 [#631](https://github.com/LifeWorks/GROOVE/issues/631) 的相消误差。详见[审计](ISSUE_RESOLUTION_AUDIT.md)和[剩余事项](REMAINING_WORK.md)。同种子跨程序的轨迹可能不同。正式运行保留原生存档、相同模型、参数及时间表。按[后续流程](UPSTREAM.md)只复核新的上游差异。

## 0.1.0 原始交付记录

> **合并后更新**　本文保留 `7a1c86ea` 验收时的分支与测试状态。随后已获准合入 `main`。后续的源码归档、共享输入修复、CPU 性能复测、可选 MPI 和 CUDA 评估、分发候选与现有开放问题见[维护报告](POST_REWRITE_REPORT.md)。

**2026-12-27 UTC · 分支 `rust-rewrite` · 候选求解器 `7a1c86ea`**

## 交付判断

**在[逐项审计](FEATURE_PARITY_AUDIT.md)界定的原版必要功能和可恢复数据范围内，Rust 已有证据可以正确完成相应模拟任务。** P0–P11 的同版证据已齐，[#101 的五项记录](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530)已写入并回读。GitHub 于 2026-12-27 04:15:13 UTC [确认关闭 #101](reports/9abu/close-101.json)。冻结的 17 个工作包已完成，未发现阻碍交付的开放问题。交付保留在 `rust-rewrite`，未合并、未发布，也未切换默认程序。

对不能从旧文件重建的状态、原版错误和未支持的分布式组合保留明确限制。两份原始输入仍不能直接运行。两种串行负载比 C++ 慢。两次严格摘要比较都保留退出 1。下文给出其结果和依据。

| 基准 | 固定版本与范围 |
|---|---|
| 原版 | [8159fc90acb159941f596a2b47c04492925f24e6](https://github.com/LifeWorks/GROOVE/commit/8159fc90acb159941f596a2b47c04492925f24e6) 的串行和 MPI 入口。原版与分支上后续的 C++ 修正分别记录。 |
| 最终求解器 | [7a1c86ea24b90a72f7442249af3c839e76d18c6e](https://github.com/LifeWorks/GROOVE/commit/7a1c86ea24b90a72f7442249af3c839e76d18c6e)，包含 #564、#565 的性能修正。 |
| 验收计划 | [a3a8edb6706524109468f6f84d71ad26d3f6af08](https://github.com/LifeWorks/GROOVE/commit/a3a8edb6706524109468f6f84d71ad26d3f6af08) 固定 [594 项](reports/9va/plan.tsv)及[登记协议](reports/9va/protocol.md)。 |
| 报告归档 | [b977f364e3c2c9f53ce79b8830517ce871f90899](https://github.com/LifeWorks/GROOVE/commit/b977f364e3c2c9f53ce79b8830517ce871f90899) 已推送到 `rust-rewrite` 并确认远端一致。[四个生产源码树](reports/9acc/production.tsv)均与候选相同。后续文档记录远端核对结果。 |
| P0 核对 | [11090cda](https://github.com/LifeWorks/GROOVE/commit/11090cda427679666a7d42023dd9932082ca16b6) 归档 [374504](reports/9acd/README.md) 的原始切点核对，修正 [#573](https://github.com/LifeWorks/GROOVE/issues/573#issuecomment-8090106998) 的单步统计。生产代码未变。 |
| Issue 结案 | [ffca4225](https://github.com/LifeWorks/GROOVE/commit/ffca42253681126284bf9c937d98049e3d6a6beb) 是关闭 #101 时的远端版本。此后的[最终核对](reports/9abu/README.md)更新台账及交付记录。本文末尾命令返回含本报告的完整提交号。 |
| 同版证据 | [bd20fc8d03338ae71291796734df9146b593e7ce](https://github.com/LifeWorks/GROOVE/commit/bd20fc8d03338ae71291796734df9146b593e7ce) 含[回归与差异](reports/9va/README.md)、[P0–P11 核对](reports/9aca/README.md)、[复核命令](TESTING.md#frozen-7a1c86ea-candidate)和[输入清单](reports/9va/inputs.tsv)。 |

候选后有测试观察器、归档工具和文档提交。#76 的 C++ 变动在测试用 `legacy_peer.cpp` 和 `legacy_history.hpp`。求解器、四个运行入口及其依赖清单与上述候选保持一致。归档提交与实测代码分开核对。

## 功能与证据

[92 项功能审计](FEATURE_PARITY_AUDIT.md)的最终分类为 A 52、B 18、C 18、D 0、待验证 0、E 4。冻结工程量 A 151、B 60、C 14，合计 225/225。四项额外增强未列入分母。该比例衡量已定义工作包的完成情况，不是对所有可能输入的覆盖率。W16 的最后 3 单位在[远端核实](reports/9acc/README.md)后计入。

| 范围 | 已核查的内容 | 边界和判据 |
|---|---|---|
| 输入、反应和调度 | [命令行、选项和样例](reports/9aax/README.md)，[条件及追加](reports/9xx/README.md)，[共享通道及基线](reports/9wh/README.md) | 支持声明顺序、首声明计数、多个条件、同产物、分次追加、改速和恢复，保留已停用规则所需历史。 |
| 运动与几何 | [纤维](reports/9zp/README.md)、[平面与锚点](reports/9wz/README.md)、[膜簇](reports/9zy/README.md)、[隔室](reports/9yt/README.md) | 核对点和刚体的位移、姿态、跨面通道、同侧结合、成环和回退。对越墙或重叠的原版结果采用独立几何判定。 |
| 结合、解离、状态与种群 | [R07 活性逆向](reports/9wy/README.md)、[多位点](reports/9aai/README.md)、[球面转换](reports/9aak/README.md)、[目标种群](reports/9zd/README.md) | 核对双向键、状态、标签、创建和销毁、速率与下一随机状态。#126 的原版计数按实际位点独立判定。 |
| 原生续跑、C++ 存档 | [格式矩阵](CHECKPOINT_MATRIX.md)、[单档入口](reports/9wm/README.md)、[串行交换](SERIAL_EXCHANGE.md)、[MPI 入口](mpi/LEGACY_ENTRY.md) | 完整自包含档可由 `-r` 与对应随机状态恢复。缺少模型声明时须提供匹配输入。无完整全局状态的旧进程文件无法当作全局周期档。 |
| 输出、下游工具及文件编辑 | [消费与拼接](DOWNSTREAM.md)、[原版旧片段](reports/9abf/README.md)、[373263、373265 同版读回](reports/9abn/README.md) | 46 项数据测试和两组编辑续跑通过。区分原版尾帧重复、XYZ 行数和 PSF 标题。保留原始文件。 |
| 现有 MPI 模型与新增分布式功能 | [原版实时消息](reports/9lm/README.md)、[374213–374217 五组核对](reports/9abr/README.md)、[通信和布局](reports/9aca/README.md) | 确定性模式保持串行顺序。独立随机流仅在显式分布式模式使用。逐模型支持范围见 [MPI 指南](mpi/README.md)。 |

[审计表](FEATURE_PARITY_AUDIT.md)列出每项 C++ 函数、Rust 路径、证据和判定。已确认的原版错误包括 #2 的跨层漏检、#7、#8 的输出问题、#126 的特定位点计数以及 #402 的自由粒子重叠。原始反例和独立依据保留在[问题台账](ISSUE_RESOLUTION_AUDIT.tsv)和[历史差异](FEATURE_PARITY_AUDIT.md#历史差异留档)。不要求错误轨迹逐字相同。未有完整参考的 #232 保持证据不足。

## 最终回归如何判定

- [373251 和 373252](reports/9va/inventory/receipts.tsv) 固定 21 项测试选择。373355 的 1,016 项和 373356 的 893 项均通过，二者有重叠。373645 验证离线串行构建，373466 和 373631 复核[安装包摘要](reports/9aca/selected/packages.sha256)。
- [96 份原始输入](reports/9va/inputs.tsv)中，373644 运行 23 份主输入，原始粒子数、10 步、串行和四进程、第三步从两进程改变布局。373683 的 68 份次级输入有 55 份普通启动、5 份追加和 6 份显式配置通过。65 份推进两步。另 1 份平面协作模型的 `nItr = 2`，从第 0 步恢复并运行到第 1 步即结束（#573）。五份追加输入先运行一步基础模型。2 份被明确阻止。另有 5 份笔记本备份未单独运行，其中 4 份完全相同，1 份仅更改 `trajWrite`。共 89 份有成功执行记录，其中 `sample_inputs` 85 份、`run_code_tests` 4 份。短程执行不代表所有示例均跑完原始长时长。
- [两份输入的阻因](reports/9aca/selected/secondary.tsv)分别为 clathrin 的 `parmsMacroRate.inp` 缺少本地 pip2 且补齐后同一产物的两个解离率 10.001708 与 11.018050 不相容（#529、#530），以及 gagLatticeRemodeling 的 `newRates.inp` 仅含改速指令，邻近的历史档缺字段（#459）。这两条均未计入成功。
- 374164 使用 1、17、123、4096 四个种子，对 23 个主模型核对[第 97 步到 200 步](reports/9aca/selected/continuation.tsv)，92 条直接与续跑结果一致。374191 的下游读取覆盖 253,028 个原子。374193 的 368 个历史片段有 3,456 份相同文件。18 条历史摘要变化对应 #172 的 45 条接触权重。[10 个受影响案例](reports/9aca/selected/pivots.tsv)直接运行、读旧档、读新档到 400 步均一致。
- #222 的未缓存原版高结合率运行超时。373327 按[独立参考](reports/9tr/README.md)核查 994 个积分值、3,720 次查询、224/224 帧，以及后续生成器状态。保留原始超时。
- [594 项作业](reports/9va/receipts.tsv)全部终止。568 项退出 0，[26 项](reports/9va/nonzero.tsv)按预登记退出 1。保留[9 次单独初始失败](reports/9va/attempts/issues.tsv)、[18 项驱动版本](reports/9va/driver_corrections.tsv)以及各自原始结果。374184 的退出 101 来自测试夹具未随驱动准备齐全。补齐后 36 张表逐一匹配。
- **374460 和 374461 两次严格检查均退出 1。** [944 张表](reports/9va/comparison.tsv)中 884 张字节相同，17 张按预先登记的列规则相同，35 个作业中的 43 张表发生变化。374477 逐一归因，[374486](reports/9acb/README.md) 从 Git 原件重新生成[43 条解释](reports/9va/differences.tsv)并逐字节匹配。变化分为输出调度及排序 19、时间原点 1、共享历史 4、同一步接触 2、过渡矩阵文件 14、分段速率历史 3。详见[逐组独立对照](reports/9va/README.md)。没有更改基准或阈值。

## P0–P11 和 #101

[阶段与作业对应表](reports/9va/priorities.tsv)含 359 项映射，详见[分阶段复核](reports/9aca/README.md)。P0–P1 见上方输入和构建。P2–P6 覆盖搜索、决策顺序、线程和 MPI 迁移。373483 的 25 组共 75 次运行组内摘要一致。373592 有 14 次跨线程数续跑，373675 复核 48 段链。373591 的 21 次混合续跑和 7 次返回纯 MPI 通过。374030 的固定四核三种布局共 9 次摘要一致。

| 阶段 | 同版结论 |
|---|---|
| P7 | 373579 的模拟传输和 Open MPI 测试通过。1、2、4 进程共 42 条进程轮次，包含空分区、有向收发及消息排序。稀疏负载仍承担集体路由开销。 |
| P8 | 373366 通过 75 项，按独立几何参考复核 93 条进程帧、15 张预设快照、29 条空分区记录、65 个唯一接触。373484 复核刚体区域。 |
| P9 | 373604 检查 16 条轨迹的 528 帧。12 条多进程轨迹全部跨区成键、迁移及释放。所有者协调端点，随机流随编号、步和通道，常规步骤无需集中持有全图。 |
| P10 | 373618 及 374483 逐步核对 395 个进程步、105 条集体通信记录、79 对文件，覆盖刚迁移的第 3 步、空分区和变进程数恢复。374480 旧参照失败保留，#572 复核 #396 的 7 行、144 字节历史差值。373499 使相关负载峰值与理想值之比从 4 降到 1。 |
| P11 | 373566 的 7 项基础物理量通过。15 个协议原始结果为 [275/276](reports/9va/statistics.tsv)，扣除 14 个共用区间后为 261/262。技术判定见下。 |

373590 的混合平面自由 R 区间为 [−0.084770368, 0.013702615]，未落在原 ±0.08 门槛内，保留 **27/28**。373734 独立样本为 [−0.015609208, 0.018580379]，**21/21**。按[预登记方法与逐种子复算](reports/9ww/README.md)核查了两种随机流、尺度、方向分量和续跑。支持科学验收的依据为独立复算与独立样本。原失败仍计入表中，没有追加种子或扩大容差。

## 串行实际模拟性能

[373255 原始计时](reports/9abm/timings.tsv) 和 [各组范围](reports/9abm/summary.tsv) 使用同一节点 gpu015、AMD EPYC 9655、CPU 0。C++ `8159fc90` 用 GCC 11.5.0 -O3，Rust `7a1c86ea` 用 rustc 1.100.0 release opt-level 3，GSL 2.6。每组预热各一次，交错三对，24 次全部完成。以下为墙钟时间中位数，单位秒。循环时间含中间定期输出。使用同一输入、种子 123，计数每 100 步、轨迹每 500 步，末帧另写，详见 [协议](reports/9abi/protocol.md) 与 [证据](reports/9abm/README.md)。

| 模型 | 粒子数 | 推进步数 | C++ 总计 | Rust 总计 | C++/Rust | C++ 循环 | Rust 循环 |
|---|---:|---:|---:|---:|---:|---:|---:|
| 自由状态切换 | 108 | 9,999 | 0.414426 | 0.164381 | 2.521 | 0.357983 | 0.117851 |
| 可逆点结合 | 2,000 | 1,999 | 1.315552 | 1.665852 | 0.790 | 1.167364 | 1.621105 |
| 多位点刚体 | 300 | 999 | 1.715949 | 3.117442 | 0.550 | 1.657378 | 3.076553 |

自由运动快 2.52 倍。后两组比 C++ 多耗时 26.6% 和 81.7%。相对 [373062 初测](reports/9abi/README.md) 的 Rust 墙钟时间分别下降 73.4% 和 37.3%，[373222](reports/9abk/README.md) 确认 25 份输出逐字节一致。原版与 Rust 的前两组计数分别为 101/101 和 21/21，端点和随机状态均一致。多位点为 2/11。独立 [373174](reports/9abl/README.md) 在第 2 步识别原版跨层漏检，`--serial-neighbors` 匹配 1,000/1,000 个计数帧及末态随机流，第 474 步一处帧最大坐标差为末位一单位。保留 [#2](https://github.com/LifeWorks/GROOVE/issues/2) 和默认完整搜索。两种轨迹工作量有别，单种子耗时不代表统计等价。

### 波动范围和并行测量

三次计时的墙钟最小到最大值如下。完整循环时间、原始样本和编译产物摘要见[同机基准](reports/9abm/README.md)。

| 模型 | C++ 秒 | Rust 秒 |
|---|---:|---:|
| 自由状态切换 | 0.414344–0.414660 | 0.164192–0.164382 |
| 可逆点结合 | 1.315489–1.315681 | 1.665803–1.665908 |
| 多位点刚体 | 1.715887–1.716131 | 3.117336–3.117582 |

P4 在 gpu015 的 64 个核上测得 65,536 粒子的[搜索加速](reports/9aca/selected/threads.tsv)为 3.669 倍，效率 5.73%，运动为 0.993 倍。高线程数对运动帮助有限。固定四核的 1×4、2×2、4×1 混合布局墙钟中位数分别为 1.29、1.28、1.19 秒。

373564、373353、373527 用 n048、n049 两台 AMD EPYC 7662，四进程各机两个，每进程 1 或 2 线程。每组 36 次启动，记录 1、2、4 进程，每种重复 3 次。以下是四进程的步计时结果。强扩展加速以相同线程数的单进程为基线。弱扩展固定每进程负载。通信占比包括进程等待。不可直接与串行可执行文件总墙钟比较。

| 模型 | 线程/进程 | 强扩展毫秒 | 加速比 | 强效率 | 弱效率 | 强通信占比 | 峰值/理想负载 |
|---|---:|---:|---:|---:|---:|---:|---:|
| [自由](reports/9aca/selected/scaling.tsv) | 1 | 42.597 | 3.3393 | 83.48% | 86.76% | 14.75% | 1.0115 |
| 自由 | 2 | 38.075 | 3.0681 | 76.70% | 83.40% | 20.69% | 1.0115 |
| [刚体](reports/9va/rigid/summary.tsv) | 1 | 119.060 | 2.0517 | 51.29% | 67.09% | 79.139% | 1.2734 |
| 刚体 | 2 | 92.929 | 1.7552 | 43.88% | 60.92% | 47.361% | 1.2734 |
| [反应点](reports/9va/reactive/summary.tsv) | 1 | 325.967 | 2.4289 | 60.72% | 60.96% | 22.259% | 1.0430 |
| 反应点 | 2 | 278.370 | 2.4553 | 61.38% | 59.98% | 24.180% | 1.0430 |

刚体 4×1 范围 115.254–717.214 毫秒，等待占比 77.638%。保留全部重复与[核绑定](reports/9aca/selected/affinity.tsv)。小模型和强相关负载需按预期的算例、硬件选择运行方式。

## GitHub、限制和交接

[逐项审计](ISSUE_RESOLUTION_AUDIT.md)覆盖初始 458 项和新增 114 项，561 项经逐项审查，11 项按原范围保留。GitHub CLI 已核实 572 项状态和 561 组标签与评论。[累计关闭 496 项](reports/9abu/final.log.txt)，其中 309 项实现修复、186 项验证修复、1 项为 [#101 的五阶段验收](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530)。76 项保持开放，包括 60 个上游缺陷、4 个验证问题、2 个后续计划项和 10 个证据不足或保留项。未发现未解决的关键 Rust 缺陷。

- [构建和安装](README.md)、[模式及兼容性](COMPATIBILITY.md)、[串行档](SERIAL_EXCHANGE.md)、[并行](mpi/README.md)、[下游](DOWNSTREAM.md)、[测试复现](TESTING.md#frozen-7a1c86ea-candidate)、[恢复](MAINTENANCE_RECOVERY.md)均可从仓库直接进入。
- 仅在 `rust-rewrite` 交付。保留独立 PBS 工作与历史日志。保留 #98、#102 和与原版无关的增强到重写之后。没有启动周期性综合回归。
- 建议在决定是否替换默认版本前，按实际工作负载评估刚体和点结合耗时，并确认历史档所需的模型与随机状态是否齐备。保留 C++ 命令和回退路径。默认分支切换、合并和发布由维护者另行决定。

用下列命令核实报告归档提交、远端分支及候选与归档的生产代码。最后一条命令在本次交付树上应无差异。

```bash
git log -1 --format='%H %s' -- rust/FINAL_ACCEPTANCE_REPORT.md
git ls-remote origin refs/heads/rust-rewrite
git diff --exit-code 7a1c86ea24b90a72f7442249af3c839e76d18c6e HEAD -- Cargo.toml Cargo.lock rust/Cargo.toml rust/src rust/rayon/src rust/mpi/src rust/mpi/build.rs rust/hybrid/src rust/mpi/Cargo.toml rust/mpi/Cargo.lock rust/rayon/Cargo.toml rust/rayon/Cargo.lock rust/hybrid/Cargo.toml rust/hybrid/Cargo.lock
```
