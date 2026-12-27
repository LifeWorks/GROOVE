# GROOVE 合并后的维护与分发结论

> **当前版本 [v0.2.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.2.0)**　见 [1.4 增量验收](FINAL_ACCEPTANCE_REPORT.md)、[三个包的验证](reports/9adx/README.md)和[发布说明](releases/v0.2.0.md)。下文保留早先 0.1.0 的维护与分发记录。

2026-12-27 UTC · 默认分支 `main` · 分发候选 [5ee2b402](https://github.com/LifeWorks/GROOVE/commit/5ee2b402aef00e7e90b4d307259fb24b308985e3)

**新模拟建议直接使用 Rust。** 原重写的 17 个工作包、P0–P11 和 [#101](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530) 已验收。原版能执行的必要模拟能力，在[功能审计](FEATURE_PARITY_AUDIT.md)列明的支持范围内已有验证依据。历史存档缺失的信息、输入矛盾和分布式模式的限制仍按[兼容性指南](COMPATIBILITY.md)处理。

[原始验收报告](FINAL_ACCEPTANCE_REPORT.md)记录求解器 `7a1c86ea` 当时的状态。本文单独记录合并后的变化。各项测试对应下列版本，未把历史全量结果重新标成新版运行。

## 交付物和使用方式

| 需求 | 用法与证据 |
|---|---|
| 首次运行 | 按[根目录示例](../README.md#build-and-run)从源码离线构建。串行模拟和下游分析仅需 Rust 工具链。 |
| 在 Kodiak 使用已验证的分发包 | [三个包和校验值](reports/9ack/README.md)在 `target/post-rewrite/5ee2b402aef0/`。提供 Linux x86-64 串行包、Open MPI 4 包、含离线依赖的并行源码包。 |
| 使用另一套 MPI | [#98](https://github.com/LifeWorks/GROOVE/issues/98#issuecomment-8116379511) 已完成。[rsmpi](rsmpi/README.md) 作为单独的可选工作区从 Git 源码构建。默认 Open MPI 4 路径保持原样。 |
| 复核原版结果 | 原引擎和构建文件共 286 个已移出活动树。[归档指南](../docs/legacy-cpp.md)区分最后合并版本 `legacy-cpp-final` 和原始对照 `8159fc90`。输入、分析数据及 16 个比较用 C++ 文件保留。 |
| 对照 GPU | [#102 的 G0–G2](reports/9acj/README.md) 已完成。实验程序只用于对照，发行包仍使用 CPU。 |

**发布状态**　GitHub 上的 v0.1.0 仍是未公开草稿，目标为 `1aae781f`，三个旧包和校验文件已核对。文中推荐的新版候选已在本地备齐，[发布说明](reports/9ack/release.md)也已准备。新版包括共享输入修复与 CPU 优化。发布前应让草稿目标、校验清单和三份附件指向同一候选。

## 本轮复核

[34 条 PBS 记录](reports/maintenance/jobs.tsv)已全部结束。28 次退出 0，6 次初跑失败。下表给出失败原因和对应复验。每一组的原始日志、队列选择、版本和回执都在对应的报告目录。

| 初跑与退出码 | 原因 | 处理与复验 |
|---|---|---|
| 375853 · 1 | #575 对照两端请求的随机状态文件不同 | [375854](reports/9ace/README.md) 五张表及十份随机状态一致。 |
| 375876 · 1 | #576 新补齐的模板与历史映射相差一个行尾空格，影响存档标识 | [375877、375879](reports/9acg/README.md) 恢复原字节。第 207 步结合后换回本地模板，第 17,486 步释放时存档一致。#529 已关闭。 |
| 375882 · 101 | #577 旧测试仍给已有本地文件的输入提供第二份映射 | [375884](reports/9ach/template.md) 分别核实历史和当前布局，保留原始参考结果。 |
| 375891 · 13 | #578 Open MPI 在根进程无任务时拒绝分发 | [375894](reports/9aci/build.md) 空任务和稀疏通信通过。 |
| 375892 · 143 | #579 MPICH 默认通信配置在该集群无法启动 | [375895](reports/9aci/build.md) 仅在 Kodiak 的 MPICH 测试环境使用 TCP。 |
| 375904 · 1 | #580 远端进程继承首节点的主机名 | [375905](reports/9aci/README.md) 在每个进程独立读主机名，按实际节点核实 75 次双节点启动。 |

- [PBS 375914–375917](reports/9ack/README.md) 从指定提交导出源码，离线安装与文档检查通过。1,020 项测试通过，59 项按原配置跳过。分段运行在第 17 步保存，续跑至第 39 步后与连续运行的存档一致。解包后验证了串行、Rayon、MPI、混合模式与下游工具。
- [CPU 同机对照 375889](reports/9ach/README.md) 使用 EPYC 7662、相同输入和输出频率。相比早期 Rust，点粒子结合和刚体三聚体耗时分别减少 20.95% 和 28.77%。与原版 C++ 相比，点粒子结合少用 11.7%，刚体三聚体仍多用 10.4%。两版 Rust 的 37 个输出文件逐字节一致。原版刚体轨迹差异和邻居顺序对照保留在报告中。
- [可选 MPI 对照](reports/9aci/README.md)涵盖 Open MPI 4.1.8、MPICH 4.1.1、1–64 进程、单节点及双节点、跨实现 4→2 进程续跑，共 159 次启动。Open MPI 5 和 Intel MPI 未实测。
- [GPU 对照](reports/9acj/README.md)包含 6 组独立搜索和 2 组完整模拟。2,000 粒子时串行 1.672 秒，GPU 4.526 秒。10 万粒子时 Rayon 32 线程 3.126 秒，预热后 GPU 2.685 秒，加上初始化估计 3.141 秒。两组模拟在五种模式下的全部输出均与各自的串行对照一致。当前没有充分依据更换默认后端。

## 当前事项

[GitHub 回读](reports/maintenance/reconciliation.txt)覆盖 579 条记录。505 条按完成关闭，57 条因终止 C++ 维护按 `NOT_PLANNED` 关闭，17 条开放。当前没有已知的 Rust 交付阻因。9 项按既有范围保留，审计结论仅适用于已审查项目。

1. 确定首个公开版本是否采用上述候选。未作决定前保留草稿和两套独立的包。
2. [#530](https://github.com/LifeWorks/GROOVE/issues/530) 需要模型作者确认父目录宏观输入的速率含义。第 184 行给出的两个换算值不一致，未代选。 [#459](https://github.com/LifeWorks/GROOVE/issues/459) 的三个历史存档需要可信的版本或缺失字段来源。
3. #246、#247、#403 等待真实复现或调度器记录，#232、#452 只在需要相应历史对照时补充。#102 暂停在 G2，后续按真实应用需求决定。详见[后续清单](REMAINING_WORK.md)及[恢复指南](MAINTENANCE_RECOVERY.md)。
