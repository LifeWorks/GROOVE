# 维护前历史输入及基线恢复演练

[最终计划](../9ga/controls/final_plan.tsv)中，159 个测试共引用历史作业 257 次。
[逐项清单](inputs.tsv)列出 15 个明示作业，另含 contact_states.pbs 默认沿用的
311340 和 311739。另有 14 处依赖须从本轮成功的父作业取值。
[7 个补充作业](../9ga/controls/final_supplement.tsv)使用同一求解器并单独核对依赖。
[打印命令及复核方法](../../TESTING.md#recovering-inputs-and-commands)。

## 三次 PBS 核验

| 作业 | 脚本和证据提交 | 结果 |
|---|---|---|
| [318951](capture.log.txt) | `48465612843fa6591d7933c8ac61bc4865f44e26` | 从 17 个历史目录保存 57 个文件。直接核对 9cv 的 62 张公共表、下游读取和 PSF 两张表。 |
| [318956](verify.log.txt) | `ab60d88f95c3977b3bcd6f0f22045d542d122cc9` | 仅用 Git 文件查验历史包和 64 张表，退出 0。 |
| [318957](restore.log.txt) | `bd379b005382ff86fd9037db5bbd7b6d2c6a551d` | 在独立目录恢复 64 张旧基线，使用 9gb 本轮原始结果重新汇总。[46 个结果摘要](restored-results.sha256)与 [9gb](../9gb/evidence.sha256)对应行逐字节一致。 |

新作业的[变量](queue.tsv)和[调度记录](receipts.tsv)另存。318957 使用 12 分钟上限。
[历史包](historical.zip)含旧作业的 job.log、可用的 manifest.sha256 和顶层 TSV。
[清单](files.tsv)给出每个文件的字节数和摘要。[版本表](sources.tsv)中的版本来自旧日志
Testing、Driver 或当时记录的 HEAD。log_exit 是日志末行，旧作业的 PBS 历史已过期。
317661 在原判据下退出 1，仍可读取其历史数据。所有统计和物理差异都保留。

[基线映射](baseline.tsv)指定旧作业、旧文件名、实际内容相同的 9gb 作业以及摘要。
复核程序从 [9gb 原始包](../9gb/raw.zip)按摘要取回文件，独立核对原 9cv 记录。
下游 results.tsv 取自 318818，psf.tsv 取自 318822。
恢复只写入新作业目录，不修改历史作业。若仅复验已有结果，
可直接运行 [Git 归档重放](../../TESTING.md#priority-evidence)，无需重建下表的程序。

## 需要重新计算时

先核对原目录 `target/pbs/作业号.bcm11` 和[日志摘要](files.tsv)。
归档只保存验证证据。全新仿真还需要模型、参考程序和中间存档。
若原始 PBS 目录缺失，按下列顺序重建所需部分，逐次核对新作业号、模型和输出。
旧版脚本从工作区取源码时，使用与当前分支隔离的历史检出。所有构建和仿真均在 PBS 内执行。

| 输入作业 | 来源与重建顺序 |
|---|---|
| 311340、311739、311745 | 原 serial 对照用 [reference.pbs](../../pbs/reference.pbs) 的基线源码。继而复现[球内自由运动](../../TESTING.md#independent-particles-in-a-sphere)及[球内成对运动](../../TESTING.md#soluble-point-pairs-in-a-sphere)。contact_states 还需传入 SPHERE_BUILD 和 SPHERE_MAIN。 |
| 316507 | 先重建 [316146 的轴向参考](../../TESTING.md#axial-pair-controls)，再按[平行纤维](../../pbs/fiber_many.pbs)的 REBUILD_RELEASE=1、MIXED=parallel 生成 316466 对照，最后按[状态解离](../../TESTING.md#stateful-two-site-assembly-exchange)修正 #88。 |
| 316853 | 旧包来自 [316809 所用源代码](https://github.com/LifeWorks/GROOVE/commit/f39e5a9548cbc227038b489cb3a0a1a497856b57)。按原版本 package.pbs 的 INCLUDE_MPI=1 生成发行包，再把 SERIAL_PACKAGE 交给 [continuation.pbs](../../pbs/continuation.pbs) 重建 92 组旧历史。 |
| 317103、317163 | 依次运行[接触状态](../../TESTING.md#contact-state-controls)和[有符号观测量](../../TESTING.md#signed-contact-observations)。 |
| 317144、317146 | [GUI 串行交换](../../TESTING.md#gui-serial-exchange)先生成表单再导出。 |
| 317199 | 用 317146 重建[独立种群观测](../../TESTING.md#independent-population-observations)。 |
| 317210、317216、317226 | 从同一组表单重建[动态种群](../../TESTING.md#dynamic-population-labels)两种参考和[耦合标签](../../TESTING.md#coupled-state-labels)。317216 另有 FIX_PARENT=1。 |
| 317233、317234、317252 | [混合观测](../../TESTING.md#mixed-independent-labels)第二列还用 316705 的状态诊断参考。以 6a78f46 运行 site_switch.pbs，SUITE=state_population、STATE_REFERENCE=1，并提供 316507 对照。然后重建[混合回传](../../TESTING.md#mixed-point-exchange)。 |
| 317661 | [历史表面循环](../../TESTING.md#four-type-surface-turnover)用 2bed265 和 SUITE=surface_cycles。单独查看原结果使用历史包。若省略 CYCLE_SOURCE，须记录失去的历史对照范围。 |

原版、诊断版和新的复算须分别标识。旧作业的材料一旦更新，先另存新编号，再核对各项差异。
