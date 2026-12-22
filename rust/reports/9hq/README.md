# 逐半径核对平面结合概率

318929 在 `05504b516fdcca9b01a89c4268f24fd2f510334f` 通过 69 个物理对照和
6 项平面单元测试。测试构建额外导出[三个完整网格](plane-grid.tsv)。
各组半径从 2 nm 开始，扩散系数 4，步长 0.1。按从零开始的序号配对，
核对两种生成半径的方法相差小于 10⁻¹² nm。将现有直接积分绝对误差限 1.1 × 10⁻⁵
应用于[全部可配对位置](comparison.tsv)。保留失败和缺少独立参考的行。

- k = 247.0475 对照 [9fp](../9fp/rate_988.tsv) 的 352 个原版结果。
  348 个通过。165、210、215 三个正值超限，215 处原版概率随距离上升，
  绝对差 5.90149 × 10⁻⁵ 以内，见 [#243](https://github.com/LifeWorks/GROOVE/issues/243)。
  290 为 [#229](https://github.com/LifeWorks/GROOVE/issues/229) 的负值之一。
  [9hb](../9hb/moderate.tsv) 的实际取样包括 210 和 215，16 条回传轨迹仍然一致。
- k = 250,000 的 [318490](../9hb/high.tsv) 仅返回 4 个值，均通过，348 行缺参考。
- k = 2,500,000 的 [318478](progress.tsv) 于 03:51:37 CST 达到四小时时限。
  [调度终态](receipts.tsv)为 −29。按完成顺序保留 220 个值，220 个均在限内，尚缺 132 行。
  复核时按半径序号配对，缺少的值保留为 missing。最大绝对差 2.873 × 10⁻⁶ 以内，序号 122。
  计时 04:00:56。[旧日志](reference.log.txt)末行误写 exit=0，见 [#245](https://github.com/LifeWorks/GROOVE/issues/245)。
  新驱动只有在输出 352 行且清单核对成功后才写成功。[六项结束状态测试](test_completion.py)
  在临时目录覆盖中断、提前退出、计算失败、部分行、核对失败及完整结束，原始 220 行保留。
- 独立的[未结合概率积分](../9hr/README.md)用于判别偏差来源。
  该对照和单元测试不改变 [#222](https://github.com/LifeWorks/GROOVE/issues/222)
  的原版端到端判定。[复核命令](../../TESTING.md#complete-planar-grids)。

318966 在 `6d68039820bc5bb20e32a114f361c3727be2758a` 按[实际提交参数](review/queue.tsv)
重读 318478 和 318929 的落盘文件，以及 9hr 的四个原始对照。
[复核日志](review/job.log.txt)与[调度终态](review/receipts.tsv)均为 0。
六项结束状态测试也通过。318478 原始退出码和缺失项保持不变。

## 仅用 Git 重建所需输入

04:25 CST，PBS [319284](recovery/receipts.tsv) 以
`e4f71b4221c447bfd8e2cd18dc523e897a785488` 执行
[恢复验证](../../pbs/plane_inputs.pbs)。从 `8159fc9` 取两个参考源文件和头文件，
按照 316146 的编译参数在新的 PBS 目录中重建。两份目标文件与 316507 中相同，
见[对象摘要](recovery/prepare-objects.sha256)。原驱动 `8cb8205` 的
[三项清单](recovery/prepare.sha256)和 318478 的 220 行进度均按字节核对。
保留[58 份输入的摘要](recovery/prepare-inputs.sha256)、[测试日志](recovery/prepare.log.txt)
和[提交参数](recovery/queue.tsv)。使用 GCC 11 和 GSL 2.6，正确完成链接。
本次只恢复输入，没有执行新的积分或重建整个 316507 对照程序。

维护后按[恢复步骤](../../TESTING.md#rebuilding-the-plane-inputs)复核。
重建的目标文件与可执行文件留在 PBS 作业目录，Git 保存源码、编译参数和验证证据。
