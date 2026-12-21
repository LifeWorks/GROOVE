# 9ch · P7 邻居交换

[计划](../../PLAN.md#distributed-mpi-acceptance-criteria)对应 [#101](https://github.com/LifeWorks/GROOVE/issues/101)。`7ed6381` 上的 316633 在 Open MPI 4.1.8 使用 1、2、4 个进程逐字节核对空轮、环、单源、多源、跳过进程 1、显式空消息。每个进程按来源升序接收。模拟传输还覆盖重复目的地、向自身发送和无效编号。运行 `python3 -B rust/reports/9ch/check.py` 复核 [42 条记录](neighbors.tsv)。

316634 空缓存离线构建串行程序并复核原生续跑。316635 和 316636 逐字节复现 [32 组纤维模式和续跑](../9bt/results.tsv)及 [36 组 MPI 候选和续跑](../9bo/candidates.tsv)。316637 通过 460 项测试。五次提交时 maggard 均有更多可用核。

稀疏接口复用现有 route，传输后端仍集体交换消息长度及数据。P8 检查三维迁移和接触归属，P10 另测通信成本。
