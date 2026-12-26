# GROOVE Rust 最终验收报告

**尚未达到正式交付条件。** 候选 `7a1c86ea24b90a72f7442249af3c839e76d18c6e` 已冻结，[9va](reports/9va/protocol.md) 统一验收进行中。暂不切换默认版本或合并。版本与判定随 [剩余任务](REMAINING_WORK.md)、[审计](FEATURE_PARITY_AUDIT.md) 和 [完成条件](DEFINITION_OF_DONE.md) 更新。

## 当前变更

已完成 W04、W01、W14、W08、W07、W10、W03、[W05](reports/9yt/README.md)。[368683](reports/9yw/README.md) 确认原版可执行的两个缺口，曾重新开放 R09a。[W17 原版重放](reports/9zd/README.md)、[变分区](reports/9zf/README.md) 和[串行检查](reports/9zi/README.md) 已关闭该项，W06 的三个[纤维输入](reports/9zj/README.md) 已通过[原版及双向交换](reports/9zm/README.md)、[固定偏移](reports/9zn/README.md) 和[分区及变分区](reports/9zp/README.md)。[R11c 的膜簇扫掠](reports/9zy/README.md) 和 [991 项串行检查](reports/9zz/README.md) 已通过。[W02](reports/9aax/README.md) 的选项、[点结合](reports/9aav/README.md) 和[模型摘要](reports/9aaw/README.md) 已通过。[W11 的历史槽位核对](reports/9jx/README.md) 关闭 R09b。[W11 恢复矩阵](SERIAL_EXCHANGE.md) 确认 O01c 的可恢复语义。[W12](reports/9abg/README.md) 关闭当前格式的片段编辑和双向读回。[W13](mpi/LEGACY_ENTRY.md) 补齐历史 MPI 终点。累计 219/225 单位，剩余 6 单位，含 6 单位最终验收和交付。[单杆](reports/9aab/README.md) 已修复，[无支架转换](reports/9aad/README.md)、[独立多通道](reports/9aag/README.md) 通过。[可溶位点](reports/9aai/README.md)、[膜脂状态](reports/9aak/README.md)、[下游读取](reports/9aal/README.md) 和[首次出生后的单档恢复](reports/9aap/README.md) 已通过。#126 的原版局部计数错误保留，Rust 使用实际绝对位点。原版的 [逆向通道](reports/9wy/README.md)、[平面积分与锚点](reports/9wz/README.md) 局限已逐项说明。单档和变速两组对照见 [366120](reports/9wm/README.md)，条件反应、隔室和停用锚点见 [366134](reports/9wv/README.md)。[刚体条件优先级](reports/9xb/README.md) 及[改速复核](reports/9xd/README.md) 已通过。[单分子多条件与原版交换](reports/9xf/README.md) 已确认，[分区计数](reports/9xm/README.md) 与[独立新增模板](reports/9xo/README.md) 已通过。[已有产物追加条件](reports/9xs/README.md)、[膜反应的延迟启用](reports/9xw/README.md) 和[耦合模块](reports/9xx/README.md) 已通过。历史输入保留 66/68。尚未达到可交付条件。[Issue 审计](ISSUE_RESOLUTION_AUDIT.md) 逐项记录分支修正和原版仍开放的问题。

## 能否完成原版模拟

当前 92 个子项中 A 50、B 18、C 18、D 0、E 4，剩 G11d 和 G11e 待验证。已完成 219/225 个冻结工作单位。批准交付仍需逐一核对同版结果、#101、Issue 结论和打包文档。

截至首轮审计 `a50688d8`，常规串行、受支持的并行模式和下游工具已有可追溯的实现。原版单档入口、部分状态反应、模型可达性及 P11 的必要判定仍待解决。首轮工作量估计约 79%，不构成发布批准。[9wh](reports/9wh/README.md) 的 365772 已关闭 W04。

| 最终检查 | 现有历史证据 | 交付判定 |
|---|---|---|
| 原版功能和样例 | [9gc](reports/9gc/README.md) 主输入 23/23，次级 66/68，运行规模、选项和时长分列 | 待同版及两份例外结论 |
| 数值、物理和统计 | [9ta](reports/9ta/README.md) 261/262 个独立区间。#208 另有 [9ff](reports/9ff/README.md) | [W14 独立重建与统计结论](reports/9ww/README.md) 已验收。保留 27/28 和 21/21，待候选复核 |
| 续跑与互换 | [历史矩阵](CHECKPOINT_MATRIX.md)、[串行](SERIAL_EXCHANGE.md)、[9uf](reports/9uf/README.md)、[9vu](reports/9vu/README.md)、[9abd](reports/9abd/README.md)、[MPI 文件](mpi/LEGACY_ENTRY.md) | W11、W13 完成。原版无完整多进程周期档。24 个单进程观察起点可读，待同版最终验收 |
| 格式与下游 | [命令](DOWNSTREAM.md)、[368 段](reports/9gc/README.md)、[历史片段](reports/9abf/README.md)、[编辑后重启](reports/9abg/README.md) | [373263](reports/9abn/README.md) 同版复核 46 项和两路编辑返回通过 |
| 串行、Rayon、MPI、混合和分布式 | [阶段作业表](reports/9ta/priorities.tsv) 及 [9ua](reports/9ua/README.md) | 待 P0–P11 同版验收和 [#101](https://github.com/LifeWorks/GROOVE/issues/101) |
| 综合回归 | 9ta 的 555 项全部终止。9ua 已提交 538 项、20 个预期非零、56 项未运行，365153 归档 | 旧批次不代替最终候选 |
| 实际模拟速度 | [9ua 反应点](reports/9ua/reactive/summary.tsv) 及 [刚体扩展](reports/9ua/rigid/summary.tsv) | [373255 同机串行实测](reports/9abm/README.md)，两项退化见下表 |
| 构建、安装、用户文档和恢复 | [入口](README.md)、[并行](mpi/README.md)、[测试](TESTING.md)、[恢复](MAINTENANCE_RECOVERY.md) | 最终检查待执行 |

## 串行实际模拟性能

[373255 原始计时](reports/9abm/timings.tsv) 和 [各组范围](reports/9abm/summary.tsv) 使用同一节点 gpu015、AMD EPYC 9655、CPU 0。C++ `8159fc90` 用 GCC 11.5.0 -O3，Rust `7a1c86ea` 用 rustc 1.100.0 release opt-level 3，GSL 2.6。每组预热各一次，交错三对，24 次全部完成。以下为墙钟时间中位数，单位秒。循环时间含中间定期输出。使用同一输入、种子 123，计数每 100 步、轨迹每 500 步，末帧另写，详见 [协议](reports/9abi/protocol.md) 与 [证据](reports/9abm/README.md)。

| 模型 | 粒子数 | 推进步数 | C++ 总计 | Rust 总计 | C++/Rust | C++ 循环 | Rust 循环 |
|---|---:|---:|---:|---:|---:|---:|---:|
| 自由状态切换 | 108 | 9,999 | 0.414426 | 0.164381 | 2.521 | 0.357983 | 0.117851 |
| 可逆点结合 | 2,000 | 1,999 | 1.315552 | 1.665852 | 0.790 | 1.167364 | 1.621105 |
| 多位点刚体 | 300 | 999 | 1.715949 | 3.117442 | 0.550 | 1.657378 | 3.076553 |

自由运动快 2.52 倍。后两组比 C++ 多耗时 26.6% 和 81.7%。相对 [373062 初测](reports/9abi/README.md) 的 Rust 墙钟时间分别下降 73.4% 和 37.3%，[373222](reports/9abk/README.md) 确认 25 份输出逐字节一致。原版与 Rust 的前两组计数分别为 101/101 和 21/21，端点和随机状态均一致。多位点为 2/11。独立 [373174](reports/9abl/README.md) 在第 2 步识别原版跨层漏检，`--serial-neighbors` 匹配 1,000/1,000 个计数帧及末态随机流，第 474 步一处帧最大坐标差为末位一单位。保留 [#2](https://github.com/LifeWorks/GROOVE/issues/2) 和默认完整搜索。两种轨迹工作量有别，单种子耗时不代表统计等价。

多节点强弱扩展、布局、通信、等待和不均衡待 9va 终态。

## 限制、问题和交接

保留 [原始差异索引](FEATURE_PARITY_AUDIT.md#历史差异留档)、[9wg](reports/9wg/README.md) 的 #456 和单档问题 [#457](https://github.com/LifeWorks/GROOVE/issues/457)。所有新 Issue 独立记录。#98、#102 留待交付后。候选提交、最终归档提交、GitHub 远端核对和 PBS 终态仍待填写。最终建议由候选实测结果决定。
