# GROOVE Rust 最终验收报告

**尚未达到正式交付条件。** 此处先记录审计基线。最终候选尚未冻结，禁止据此切换默认版本或合并。版本与判定随 [剩余任务](REMAINING_WORK.md)、[审计](FEATURE_PARITY_AUDIT.md) 和 [完成条件](DEFINITION_OF_DONE.md) 更新。

## 当前变更

已完成 W04、W01、W14、W08、W07、W10、W03、[W05](reports/9yt/README.md)。[368683](reports/9yw/README.md) 确认原版可执行的两个缺口，曾重新开放 R09a。[W17 原版重放](reports/9zd/README.md)、[变分区](reports/9zf/README.md) 和[串行检查](reports/9zi/README.md) 已关闭该项，W06 的三个[纤维输入](reports/9zj/README.md) 已通过[原版及双向交换](reports/9zm/README.md)、[固定偏移](reports/9zn/README.md) 和[分区及变分区](reports/9zp/README.md)。[R11c 的膜簇扫掠](reports/9zy/README.md) 和 [991 项串行检查](reports/9zz/README.md) 已通过。[W02](reports/9aax/README.md) 的选项、[点结合](reports/9aav/README.md) 和[模型摘要](reports/9aaw/README.md) 已通过。[W11 的历史槽位核对](reports/9jx/README.md) 关闭 R09b。[W11 恢复矩阵](SERIAL_EXCHANGE.md) 确认 O01c 的可恢复语义。[W12](reports/9abg/README.md) 关闭当前格式的片段编辑和双向读回。[W13](mpi/LEGACY_ENTRY.md) 补齐历史 MPI 终点。累计 219/225 单位，剩余 6 单位，含 6 单位最终验收和交付。[单杆](reports/9aab/README.md) 已修复，[无支架转换](reports/9aad/README.md)、[独立多通道](reports/9aag/README.md) 通过。[可溶位点](reports/9aai/README.md)、[膜脂状态](reports/9aak/README.md)、[下游读取](reports/9aal/README.md) 和[首次出生后的单档恢复](reports/9aap/README.md) 已通过。#126 的原版局部计数错误保留，Rust 使用实际绝对位点。原版的 [逆向通道](reports/9wy/README.md)、[平面积分与锚点](reports/9wz/README.md) 局限已逐项说明。单档和变速两组对照见 [366120](reports/9wm/README.md)，条件反应、隔室和停用锚点见 [366134](reports/9wv/README.md)。[刚体条件优先级](reports/9xb/README.md) 及[改速复核](reports/9xd/README.md) 已通过。[单分子多条件与原版交换](reports/9xf/README.md) 已确认，[分区计数](reports/9xm/README.md) 与[独立新增模板](reports/9xo/README.md) 已通过。[已有产物追加条件](reports/9xs/README.md)、[膜反应的延迟启用](reports/9xw/README.md) 和[耦合模块](reports/9xx/README.md) 已通过。历史输入保留 66/68。尚未达到可交付条件。[Issue 审计](ISSUE_RESOLUTION_AUDIT.md) 逐项记录分支修正和原版仍开放的问题。

## 能否完成原版模拟

截至首轮审计 `a50688d8`，常规串行、受支持的并行模式和下游工具已有可追溯的实现。原版单档入口、部分状态反应、模型可达性及 P11 的必要判定仍待解决。首轮工作量估计约 79%，不构成发布批准。[9wh](reports/9wh/README.md) 的 365772 已关闭 W04。

| 最终检查 | 现有历史证据 | 交付判定 |
|---|---|---|
| 原版功能和样例 | [9gc](reports/9gc/README.md) 主输入 23/23，次级 66/68，运行规模、选项和时长分列 | 待同版及两份例外结论 |
| 数值、物理和统计 | [9ta](reports/9ta/README.md) 261/262 个独立区间。#208 另有 [9ff](reports/9ff/README.md) | [W14 独立重建与统计结论](reports/9ww/README.md) 已验收。保留 27/28 和 21/21，待候选复核 |
| 续跑与互换 | [历史矩阵](CHECKPOINT_MATRIX.md)、[串行](SERIAL_EXCHANGE.md)、[9uf](reports/9uf/README.md)、[9vu](reports/9vu/README.md)、[9abd](reports/9abd/README.md)、[MPI 文件](mpi/LEGACY_ENTRY.md) | W11、W13 完成。原版无完整多进程周期档。24 个单进程观察起点可读，待同版最终验收 |
| 格式与下游 | [命令](DOWNSTREAM.md)、[368 段](reports/9gc/README.md)、[历史片段](reports/9abf/README.md)、[编辑后重启](reports/9abg/README.md) | W12 完成，待同版复核 |
| 串行、Rayon、MPI、混合和分布式 | [阶段作业表](reports/9ta/priorities.tsv) 及 [9ua](reports/9ua/README.md) | 待 P0–P11 同版验收和 [#101](https://github.com/LifeWorks/GROOVE/issues/101) |
| 综合回归 | 9ta 的 555 项全部终止。9ua 已提交 538 项、20 个预期非零、56 项未运行，365153 归档 | 旧批次不代替最终候选 |
| 实际模拟速度 | [9ua 反应点](reports/9ua/reactive/summary.tsv) 及 [刚体扩展](reports/9ua/rigid/summary.tsv) | 尚无最终同机 C++ 与 Rust 配对数据，不能推断端到端提升 |
| 构建、安装、用户文档和恢复 | [入口](README.md)、[并行](mpi/README.md)、[测试](TESTING.md)、[恢复](MAINTENANCE_RECOVERY.md) | 最终检查待执行 |

## 最终性能表

同机串行配对按 [W16](REMAINING_WORK.md) 执行。正式记录须包含模型、步数、数量、输出频率、编译器、优化选项、硬件与绑核、原始计时范围及中位数、C++/Rust 比和输出核对。多节点强弱扩展另报布局、通信、等待与不均衡。性能退化与限制要与提升一同列出。

## 限制、问题和交接

保留 [原始差异索引](FEATURE_PARITY_AUDIT.md#历史差异留档)、[9wg](reports/9wg/README.md) 的 #456 和单档问题 [#457](https://github.com/LifeWorks/GROOVE/issues/457)。所有新 Issue 独立记录。#98、#102 留待交付后。候选提交、最终归档提交、GitHub 远端核对和 PBS 终态仍待填写。最终建议由候选实测结果决定。
