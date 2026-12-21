# 历史检查点及条件格式审查

2026-12-21 · 9cw。版本号属于 Rust 原生格式。C++ 串行文件是一份文本和配套的 GSL 随机数状态。旧 C++ MPI 消息不使用该格式。其余版本参见[存档清单](ARCHIVE_AUDIT_2026-12-19.md)和[逐输入核验](reports/567d38852001/audit.tsv)。

| 版本 | 写入条件及恢复语义 | C++ 交换边界 | 直接检查入口 |
|---|---|---|---|
| v1 | 早期独立粒子。无下一编号或连接图，按当前数量建立 ID 游标，升级到当前独立粒子格式 | 无法从旧数据重建未知删除历史。使用原始 fixture，核验升级后中段导出和回读 | [旧文件](tests/fixtures/create_destroy/v1.rsdat) 与 [old_executable_checkpoint_upgrades_and_continues](tests/complexes.rs) |
| v3 | 点对的旧状态保留活跃键和相遇权重，缺少累计计数。以加载步为原点，升级后仍保留该原点 | 缺失的早期事件无从推断。要求完整计数的串行导出会拒绝，并且不建立输出目录 | [旧文件](tests/fixtures/events/partial-v3.txt) 与 [v3_counter_origin_survives_v4_restart](tests/coupled.rs) |
| v11 | 在父模型上追加模板，保存追加时间和新的位点序列。验证空闲及已占用表面状态 | 需要匹配父模型和追加参数。普通 C++ 文本没有通用的追加历史，不能用于无条件重建 | [add 模块](tests/coupled.rs) |
| v12 | 独立源汇保留删除抽样顺序。顺序可以省略时仍可能写 v2 | 用 C++ monomer list 恢复抽样顺序，验证连续两次原生拆分。原始退休编号历史另行保留 | [independent 模块](tests/serial.rs) |
| v13 | 点对变速后保存旧模型指纹及当前历史所属核 | 仅接受匹配的父模型和速率覆盖。短程比较串行后缀、每步 GSL 和错误输入拒绝 | [four_serial_suffixes_every_rng_and_intermediate_checkpoint](tests/rate_restart.rs) |
| v23 | 多锚点开环后保留仍有效但未投影的端点。再次闭环或端点解离后可返回 v15 | 旧串行记录缺少这一集合。存在历史时保留原生文件，跟踪 [#65](https://github.com/LifeWorks/GROOVE/issues/65) | [restore_after_opening_each_ring_edge](src/assembly/cluster.rs) |
| v24 | 双位点刚体移除，按原抽样顺序保存自由单体 ID | 旧串行文件缺少退休编号时不能还原删减后的原始身份。Rust 导出 RX1 和按顺序排列的槽号 | [9cp](reports/9cp/README.md) |
| v25 | 固定种群独立状态反应，按标签顺序保存累计值 | 需配对的反应标签、计数和随机流。相同起点多条条件转换仍保留原生文件 | [9cq](reports/9cq/README.md) |
| v26 | 单位点可逆反应启用转移表，在 v4 的图、历史和计数后追加每类矩阵、寿命及计时起点 | 采用原生续跑。未开启转移表时继续用 v4 | [GUI 点反应及恢复](tests/gui_pairs.rs) |
| v27 | 启用转移表的点对变速，保留 v13 的父模型信息及 v26 的表格 | 采用原生续跑。未开启转移表时继续用 v13 | [变速与解离](tests/gui_pairs.rs) |
| v28 | 游离点接触切换，保留上一步相遇核编号 | 方向改变时沿用上一方向的存活权重。仅原生，未启用转移表 | [切换测试](tests/gui_pairs.rs) |
| v29 | v28 及每类转移表 | 同上，含转移矩阵、寿命和起始时刻 | [144 组拆分和 432 个并行段](reports/9cx/README.md) |

## 交换时的使用顺序

1. 保留原始输入、模板、原生文件、相同迭代的随机状态和运行参数。使用与源文件匹配的父模型或覆盖输入。
2. 先查版本和语义，再比较同一模型的直跑、原生拆分、Rust 导出回读、C++ 生成后导入及 C++ 续跑。分别检查存活编号、坐标、图、事件及随机状态。
3. C++ 输出的 XYZ 保留六位小数。另行查看[格式化前的差异](reports/e2e89a33e784/late.tsv)。数值接近仍可能在后续判定相等或临界碰撞时分叉。
4. 只有在具备完整所需字段时才交换。保留未支持模式的拒绝测试，避免伪造已丢失的历史。
