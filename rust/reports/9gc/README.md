# 9gc 维护前最终同版回归

2026-12-22 04:00 CST 冻结并启动 `a83097922c79c07b24170c99dc6419d4c9f94691`。
求解器和测试驱动保持该版本。04:47 CST，319315 只用 Git 文件重现了原判定。
[功能矩阵](../../FEATURE_MATRIX.md)、[P0–P11 对应表](../../PRIORITIES.tsv)和
[维护恢复指南](../../MAINTENANCE_RECOVERY.md)列出验收范围与后续任务。

| 范围 | 实测结果 | 应如何解读 |
|---|---|---|
| [265 项主回归](queue.tsv) | [253 项退出 0，12 项退出 1](receipts.tsv) | 12 项均为运行前已知差异，逐项列在下文。部分退出 0 的脚本也保留模型差异。 |
| [线程](threads/queue.tsv)、[连续重启](chains/queue.tsv)、[混合运行](hybrid/queue.tsv) | 7 项退出 0 | 与主回归合计 272 项，260 项退出 0。 |
| [376 张结果表](tables.tsv) | 367 张逐字节匹配，6 张按预定规则匹配，3 张变化 | [严格比较](offset/strict.txt)仍退出 1。六个历史版本对照把三张表中的 [8 行变化](offset/README.md)定位到 #237。 |
| [9 组统计方案](review/ensembles.tsv) | [185/186](statistics.tsv) | #208 保留原判定。统计项与作业数分开计。 |
| [中断](attempts/README.md)和[缺失](absent/README.md) | 41 次中断，1 次缺少输出 | 42 次按原提交和资源复跑，均已取得完整结果。包括第一次尝试共 314 次候选作业。 |

[第一轮](../9ga/README.md)和[第二轮](../9gb/README.md)分别使用 f9b5e3c 和 e3ef775。
[9gu](../9gu/README.md)在冻结前确定 265 项主回归、376 张结果表和 12 项预期差异。
冻结后只增加证据采集和复核，未改动求解器或原验收标准。

## 串行、输入与输出

- 319069 串行 737 项，319075 发行构建 637 项。319038 核对 69 项物理测试和 6 项平面测试。
  各组范围重叠。原始记录见[每个作业的退出码和测试数](outcomes.tsv)。
- 319074 [主输入](suite.tsv) 23/23。319085 [次级输入](secondary.tsv) 66/68。
  clathrin_pioneer 的 parmsMacroRate.inp 第 184 行为同一产物指定了两个不一致的解离速率。
  gagLatticeRemodeling 的 newRates.inp 需要匹配的基础模型。两者仍保留受阻状态。
- 319053 核对离线串行构建。318971 和 319063 核对[发行包](packages.sha256)。
  319113 对 4 个种子和 23 个主输入做 [92 条续跑](continuation.tsv)，结果均等同于直跑。
  318974 对照 [25 个模型](rayon.tsv)，每个模型使用 1、2、4 线程。
- 319119 核对 GUI、格式和旋转。319242 读取 [92 份下游输出](downstream.tsv)，共 253,028 个原子。
  319245 核对 [368 段轨迹](segments.tsv)、[PSF](psf.tsv)和 [10 个历史重启点](pivots.tsv)。
  保留 [#172](https://github.com/LifeWorks/GROOVE/issues/172) 的历史差异。
  [各表的原始文件名和实际作业号](tables.tsv)用于区分不同目录中的同名表。
- 319206 隔室穿越 120 条，319211 同侧成键 48 条。参见 [#237](https://github.com/LifeWorks/GROOVE/issues/237)
  的[修复说明](../9hh/README.md)与 [#238](https://github.com/LifeWorks/GROOVE/issues/238)
  的[原始失败](../9gb/README.md)。
- 319251 检查 896 条 GUI 混合记录，319259 检查 792 条 MPI 编辑记录。
  [刚体重启](bodies.tsv)中 384 条的计数、随机数、观测、原生重启和返回 C++ 均匹配，
  300 条能从 C++ 导入，余下 84 条需要 RX1。坐标 381/384，另 3 条来自 both/replace 种子 123。
- [#222 平面原版比较](../9hq/README.md)在冻结前单独运行，高速率仍缺 132 行。
  319038 的网格复核和[独立积分](../9hr/README.md)分别列出。

## 12 项未通过

保留以下 12 个退出 1 的作业。各行按原脚本的成功案例数或统计区间数报告。
[原始记录](raw.zip)和[判据](../9gu/jobs.tsv)可逐一复核。诊断组另列。

| 作业 | 原始比较 | 通过 | 问题 |
|---|---|---:|---|
| 319003 | [平面与混合点模型](domain_planes.tsv) | 27/28 | [#208](https://github.com/LifeWorks/GROOVE/issues/208) |
| 319203 | [隔室原版](compartment_switch_distinct_pair_2_stock.tsv) | 22/32 | [#167](https://github.com/LifeWorks/GROOVE/issues/167) |
| 319121 | [表面变速](surface_rates.tsv) | 50/64 | [#179](https://github.com/LifeWorks/GROOVE/issues/179)、[#194](https://github.com/LifeWorks/GROOVE/issues/194) |
| 319128 | 表面接触首组 | 7/8 | [#181](https://github.com/LifeWorks/GROOVE/issues/181)、[#183](https://github.com/LifeWorks/GROOVE/issues/183) |
| 319132 | 表面接触首组重放 | 7/8 | [#181](https://github.com/LifeWorks/GROOVE/issues/181)、[#183](https://github.com/LifeWorks/GROOVE/issues/183) |
| 319144 | 表面接触第四组 | 6/8 | [#181](https://github.com/LifeWorks/GROOVE/issues/181)、[#183](https://github.com/LifeWorks/GROOVE/issues/183) |
| 319147 | [表面前缀](surface_prefix.tsv) | 22/32 | [#179](https://github.com/LifeWorks/GROOVE/issues/179) |
| 319156 | [球面簇](surface_cluster_plain.tsv) | 0/24 | [#185](https://github.com/LifeWorks/GROOVE/issues/185) |
| 319168 | [表面循环](surface_cycles_threshold.tsv) | 47/48 | [#194](https://github.com/LifeWorks/GROOVE/issues/194) |
| 319171 | [表面时间序列原版](surface_timeline.tsv) | 46/64 | [#179](https://github.com/LifeWorks/GROOVE/issues/179)、[#194](https://github.com/LifeWorks/GROOVE/issues/194) |
| 319176 | [表面时间序列 surface](surface_timeline_surface.tsv) | 62/64 | [#194](https://github.com/LifeWorks/GROOVE/issues/194) |
| 319181 | [表面时间序列 center](surface_timeline_center.tsv) | 48/64 | [#179](https://github.com/LifeWorks/GROOVE/issues/179) |

319132、319136、319139、319144 的[四组接触](contacts.tsv)合并为 29/32。
319128 复用首组输入，单独记录。三份接触表可分别通过作业号读取。
诊断条件下的通过数与上表原判定分开保存。

| 作业 | 诊断组 | 通过 | 对应原作业 |
|---|---|---:|---|
| 319155 | [隔室修订版](compartment_switch_distinct_pair_2.tsv) | 32/32 | 319203 |
| 319124 | [表面变速](surface_rates_reference.tsv) | 64/64 | 319121 |
| 319152 | [表面前缀](surface_prefix_reference.tsv) | 32/32 | 319147 |
| 319161 | [球面簇](surface_cluster_reference.tsv) | 24/24 | 319156 |
| 319185 | [表面时间序列双项诊断](surface_timeline_both.tsv) | 64/64 | 与 319171、319176、319181 共用 64 个输入 |

```bash
for job in 319128 319132 319144
do
    python3 -B rust/reports/9ga/pack.py 9gc --show "$job" surface_contacts.tsv
done
```

## 线程和混合并行

318983 构建测试程序，319177 读取 318974 的串行与 Rayon 输出，319229 完成[1–64 线程复核](threads/receipts.tsv)。
两个模型共 [14 次变更线程数续跑](threads/restarts.tsv)。319231 另在 n048 上运行[连续重启](chains/chain.tsv)，
按升序和降序改变执行方式。48 个运行段中切换 32 次，[两组各 244 个输出文件](chains/files.tsv)均与对应串行文件一致。

319177 在 [n099](threads/threads.log.txt) 的 [AMD EPYC 9654](threads/cpu.txt) 上使用 64 核分配。
65,536 个自由粒子，每项 [5 个计时块](threads/timings.tsv)。下表列出中位秒数和相对串行的加速比。
[效率和资源用量](threads/results.tsv)与[构建清单](threads/manifest.sha256)单列。
搜索在 64 线程时用时最短，运动在 32 线程时与串行接近，64 线程时略慢。
这些数值只描述本次分项测试。

| 执行方式 | 运动秒数 | 运动加速比 | 搜索秒数 | 搜索加速比 |
|---|---:|---:|---:|---:|
| 串行 | 0.072464 | 1.0 | 0.186454 | 1.0 |
| 1 | 0.133822 | 0.541493 | 0.228471 | 0.816097 |
| 2 | 0.095112 | 0.761877 | 0.155477 | 1.19924 |
| 4 | 0.085151 | 0.851005 | 0.095467 | 1.953081 |
| 8 | 0.076743 | 0.944235 | 0.058912 | 3.164942 |
| 16 | 0.074749 | 0.96943 | 0.038279 | 4.870902 |
| 32 | 0.071841 | 1.008671 | 0.028375 | 6.571096 |
| 64 | 0.075204 | 0.963559 | 0.0244 | 7.641674 |

319236 复核 [21 次混合重启](hybrid/restarts.tsv)和 7 次切回纯 MPI。
319261 在 n048、n049 两台 [AMD EPYC 7662](hybrid/nodes.txt) 上核对 [3 次跨节点恢复](hybrid/nodes.tsv)。
319262 在 n100 的 [AMD EPYC 9654](hybrid/scale.txt) 上各跑三遍，固定四核时，
[1×4、2×2、4×1 的中位耗时](hybrid/summary.tsv)分别为 2.06、2.46、1.53 秒。
该测试包含进程启动与输出，扩展性测量另计步内耗时。

## P0–P11 与 Issue 101

[阶段索引](../../PRIORITIES.tsv)按阶段给出作业号、求解器、脚本版本和证据路径。
[功能矩阵](../../FEATURE_MATRIX.md)另按 36 组列出源文件范围。
[#101](https://github.com/LifeWorks/GROOVE/issues/101) 的五个任务仍需按实际覆盖范围验收。
保留 Open MPI。分区随机流只适用于[显式启用的点模型](../../mpi/README.md#opt-in-distributed-point-runs)。
#98 和 #102 等整个重写完成后再考虑。

| 阶段 | 这次实际覆盖的内容 | 仍需留意 |
|---|---|---|
| P0 | 319069、319075、319074、319085、319113、319119、319242、319245。另有 [57 个专项](../9ga/controls/final.tsv)与逐项对照相同。 | 受阻输入、跨版本差异、原版差异和高频平面比较均保留。 |
| P1 | 319053 空缓存离线串行构建。318971、319063 解包重建并复核可选程序。 | 保留[摘要](packages.sha256)，可选依赖与环境见[构建说明](../../README.md)。 |
| P2 | 318973、318974、318976 和串行测试覆盖候选顺序、等距、截断值和运动。 | 反应选择、重试和有序随机数仍保持串行语义。 |
| P3 | 75 次多线程运行、14 次改变线程数的重启、48 段连续重启。 | 全部线程数覆盖增长和大规模自由运动两个模型。 |
| P4 | 319177 在 n099 测运动和搜索。64 线程的搜索效率约 11.94%。 | 运动在该节点没有明显加速。 |
| P5 | 318973、319034、319044、319080、319009、319039 复核候选、裁决、迁移、消息和分片续跑。 | 确定性模式仍有全局协调。旧进程的实时归属仍需扩展。 |
| P6 | 319236、319261、319262 覆盖七个模型的重启以及跨节点和固定四核的布局。 | 计时范围见上文。 |
| P7 | 318970 在 1、2、4 进程下核对六种邻居交换，共 [42 轮](idle.tsv)，含单向、空发送和空归属。 | 成本包括长度交换及底层集体路由。 |
| P8 | 318976 的 39 项测试通过。按[独立几何对照](../9ci/README.md)复核 93 条进程帧、15 张快照、65 个唯一接触。 | 该对照使用预定运动。 |
| P9 | 319030 的 [528 帧](../9cj/README.md)覆盖四个种子各四种布局，12 条多进程路径都有跨区成键、迁移和解离。319237、319255、319258、319047、319017 扩大规则及状态覆盖。 | 局部反应决策限于已支持的点模型。一般多位点刚体图和任意规则组合尚待扩展。 |
| P10 | 319039 复核 [395 个进程步](exchange.tsv)、[105 条集体通信](collectives.tsv)和 [79 对文件](paired.tsv)。[负载](traffic.tsv)从单区 512 改为 128、128、127、129。319087、319253、319268 核对分区输出。 | 初始化和重启仍有全局操作。按轴分区对强相关分布可能偏斜。 |
| P11 | 319298 在双节点测强弱扩展。319314 和 319315 复核[九组方案](review/ensembles.tsv)。 | 原统计判据 185/186。速度测量只覆盖自由扩散与迁移。 |

### 统计和扩展性

[9 个原始方案](review/ensembles.tsv)含 11 张输入表。三种布局每种读取 233,472 行。
这些行包含同一输入的关联测量。319315 使用原比较器从归档的逐行数据重算区间，
与[各组原判定](statistics.tsv)一致。唯一失败是 319003 的 [combined free_R 配对区间](domain_planes.tsv)
[−0.084770368, 0.013702615]，下端低于 −0.08。保留
[#208](https://github.com/LifeWorks/GROOVE/issues/208) 的 27/28。
319233 的[独立横向对照](domain_lateral.tsv)为 21/21，319234 的旋转对照为 17/17。

319298 在 n048、n049 两台 [AMD EPYC 7662](machines/hardware.txt) 上[各分配四核](machines/allocation.txt)。
[36 次启动](affinity.tsv)均核对同一布局内的物理核绑定。每个配置跑三次，
使用[原始步内计时](timings.tsv)和[全部 12 个配置](scaling.tsv)。
下表只列四进程的结果。强扩展加速比和弱扩展效率均相对于相同线程数的单进程。
PBS 报告 elapsed 为零，[终态](receipts.tsv)的起止时间为 04:34:56 至 04:36:27 CST。

| 每进程线程数 | 强扩展加速比 | 强扩展效率 | 强扩展通信占比 | 弱扩展效率 | 弱扩展通信占比 |
|---:|---:|---:|---:|---:|---:|
| 1 | 2.5247 | 63.12% | 27.32% | 79.99% | 13.16% |
| 2 | 3.1173 | 77.93% | 19.78% | 78.53% | 15.04% |

## 调度和归档

- [1,360 份队列观测](scheduling/decisions.tsv)对应 272 个被采用的作业。
  maggard 117 个、capybara 103 个、craven 52 个。逐次比较五个队列的可用资源与排队情况。
  kevlishvili 分配不足。zeke 此前有 317039、317047 启动失败，保留观测并标记原因。
- [#246](https://github.com/LifeWorks/GROOVE/issues/246) 记录 5 次 MPI 异常退出，
  [#247](https://github.com/LifeWorks/GROOVE/issues/247) 记录 36 次集中超时。
  [41 次原始尝试](attempts/receipts.tsv)保留 [205 份观测](attempts/decisions.tsv)。
  319239 保存[116 项中断材料](attempts/files.tsv)。319301 从 Git 复核首批记录。
- 319300 汇总时发现 [#248](https://github.com/LifeWorks/GROOVE/issues/248)。
  319217 报告退出 0 但缺少输出，保留[原始记录](absent/README.md)与[另 5 份观测](absent/decisions.tsv)。
  319302 同参数复跑，48 行与对照完全相同。319313 复核了全部 42 对记录。
  已完成的统计判定未作替换。
- 319309 重新汇总。319310 写入[原始包](raw.zip)，319311 用 Git
  [读回 903 份文件](archive/readback.log.txt)，共 645 份独立内容。
  [归档脚本与提交](archive/queue.tsv)和 [PBS 终态](archive/receipts.tsv)逐项保留。
- 319314 在 `b2fbd0fd7a50f09d0d384465e97b8127eac18123`
  [核对原运行和归档](review/capture.log.txt)。319315 在
  `a90023318c03835379122c3d3dfab58c62ca119d` 仅用 Git 进行[独立重放](review/verify.log.txt)。
  两次[复核提交](review/queue.tsv)及[终态](review/receipts.tsv)与求解器分开。
  [另 75 份观测](scheduling/support.tsv)覆盖 7 个归档检查、6 个历史对照和 2 个统计复核。
  这些辅助作业中的 319300 退出 1，原因和重做记录见上文。

在仓库根目录可按作业号或测试名读取单个文件。完整归档和统计核验通过
[PBS 重放命令](../../TESTING.md#final-candidate-replay)运行。

```bash
python3 -B rust/reports/9ga/pack.py 9gc --show 319003 job.log
python3 -B rust/reports/9ga/pack.py 9gc --show domain_planes intervals.tsv
python3 -B rust/reports/9ga/pack.py 9gc --show 319302 rigid_sequence.tsv | sha256sum
```
