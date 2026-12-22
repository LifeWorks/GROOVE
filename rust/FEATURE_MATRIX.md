# GROOVE 功能迁移矩阵

2026-12-21 · 9cv。按功能边界审查。基线 `8159fc9` 的 278 个文件各有一个主要审查入口，另列两份新增的 C++ 兼容头文件。同一文件可参与多个功能，文件归类仅用于定位。[逐文件清单](FEATURE_MATRIX.tsv)标明来源、Rust 入口和证据。

共 36 个功能组。✅ 指定范围通过 2 组，🟢 待扩大验证 17 组，🟡 部分支持 16 组，🔴 未实现 0 组，⚪ 无需复制实现 1 组。各组工作量差异很大，不按行数或文件数计算完成百分比。

✅ 适用于清单所述测试范围。🟢 表示已有实现和对照，需扩展边界。🟡 仍有已知限制。🔴 需要实现或明确兼容性方案。⚪ 仅排除特定实现细节。🐛 问题独立跟踪，修复后保留原始记录。缺失项的链接是审查背景。

## 验收记录

[9cv 同版复核](reports/9cv/README.md)覆盖 472 项常规测试、41 张表、两套离线包、输入清单、75 组 Rayon 对照、GUI 导出和 92 组 200 步续跑。另有 69 项物理测试，与常规测试有重合。下表保留每组的适用范围。

1. R01 [多体竞争](reports/dbaf1815b0f3/README.md)保留 #80 的 15 个快速解离差异。[跨纤维再结合](reports/9bz/README.md)已通过 168 组对照。
2. I05 [多次变速](TESTING.md#ordered-restart-changes)和[双位点追加](reports/9cd/README.md)。O01 分开验证原生、串行和进程消息。查阅[存档审查](ARCHIVE_AUDIT_2026-12-19.md)和[版本对照](CHECKPOINT_MATRIX.md)。
3. P01、P03 已验证[分布式竞争选择](reports/9cd/README.md)，已复核[消息量](reports/9cg/README.md)和[P7 邻居交换](reports/9ch/README.md)，另见[分项计时](reports/9cv/EXCHANGE.md)及[P8–P11 同版对照](reports/9cv/README.md)。P02 已实现[离线接收合并](mpi/README.md#applying-a-sequence-of-sends)、[进程间迁移](reports/9bp/README.md)和[混合进程回传](reports/9co/README.md)。
4. 参见[独立状态标签](reports/9cq/README.md)、[种群串行交换](reports/9cp/README.md)、[双位点种群更新](reports/9cn/README.md)、[交替变速](reports/9cm/README.md)、[同版回归和显式膜重试](reports/9ce/README.md)、[多伙伴竞争](reports/9ca/README.md)及[隔室对照](reports/9cc/README.md)。保留 #87 的三例差异。

## 按功能审查

| 编号 | 范围 | 状态 | 基线文件数 | Rust 入口 | 测试或审查记录 | 后续验收 |
|---|---|---|---:|---|---|---|
| I01 | 命令行、串行执行和调度 | 🟡 部分支持 | 4 | [cli](src/cli.rs)、[simulation](src/simulation.rs)、[output](src/output.rs) | [schedule.rs](tests/schedule.rs) | 原命令行开关、调度与续跑有测试。旧串行存档使用显式导入，MPI 不从原进程文件自动恢复 |
| I02 | 数组、布尔、注释和输入段 | ✅ 指定范围通过 | 3 | [input](src/input.rs) | [serial.rs](tests/serial.rs) | 保留错误分隔符拒绝测试 |
| I03 | 模型、模板与 BNGL 语法 | 🟡 部分支持 | 11 | [input](src/input.rs)、[reaction](src/reaction.rs)、[site_rules](src/site_rules.rs) | [inventory.rs](tests/inventory.rs) | 13 个默认例外已分为 5 个备份、6 个需要显式参数和 2 个有明确阻因的输入。9eg 对键或状态声明后新增的坐标报告行号，防止串行读入差异 |
| I04 | 反应与状态编译 | 🟡 部分支持 | 11 | [reaction](src/reaction.rs)、[site_rules](src/site_rules.rs) | [coupled.rs](tests/coupled.rs) | 双位点状态选择、产物编号、催化解离及双向交换通过，96 组多伙伴竞争、24 组状态相关种群原生续跑通过，第一步诊断参考双向交换通过。新增游离点单向和可逆接触切换及方向计数。9ed 三至七位点 108 例和 324 次续跑通过。9eh 新增多行速率 80 例、8 例超限拒绝和 240 次续跑。9ei 的条件和无条件竞争 120 组、360 次续跑核对通过。9ft 修复 #220，交错编号 160 组、解离切换双向声明顺序 96 组通过 |
| I05 | 续跑、追加和速率替换 | 🟡 部分支持 | 3 | [checkpoint](src/checkpoint.rs)、[input](src/input.rs)、[reaction](src/reaction.rs) | [rate_restart.rs](tests/rate_restart.rs) | 体相点追加及变速已覆盖原有生成、移除通道，盒内与球内双位点两轮追加共 48 组通过，宏观与内禀速率交替更新 48 组通过。9dc 的 136 组接触追加与变速、408 个并行段通过。9dz 复核分区变速的 360 段和 1,928 次权重更新，9ea 重放 2,480 个追加点，9eb 的 200 组关闭与追加次序和 600 个并行段通过。9ec 扩展到 264 组、792 个确定性并行段和 460 个分区段，核验关闭后重新启用。9eg 的两次多位点追加共 48 组，96 次原生续跑和 144 次串行交换通过。9ej 的刚体多次变速 196 组、392 次原生续跑和 980 次串行交换通过。9ek 的 48 组交错变速与追加共 288 次原生、336 次导入和 96 次 C++ 续跑通过。9el 的 72 组三次膜杆追加和 288 次续跑通过。9em 核验各阶段串行导入和写回，9en 核对膜模型三次变速与两次追加的 64 组次序及 60 个 v40 切点。9eo 双杆变速与 9ep 单类分子先变速再追加覆盖 64 组，核验累计释放历史 #184。9et 的 192 个变速断点双向复核，原版 46/64，分离 #179 和 #194 后 64/64。9fm 球内追加 128 个编辑断点及 288 个分区运行段通过。9fn 补齐 432 个平面与混合分区段及 16 组混合串行回传 #212、#213。9fo 轴向追加 576 段和 48 次回传通过，保留 #214 的窄盒例外。9fq 复核 1,872 段确定性并行编辑及 31,696 个文件。9fv 验证 144 组多批追加刚体计数。9fw 复核 1,062 段刚体跨模式续跑及 22,224 个文件 |
| I06 | 可观测量和反应标签 | 🟡 部分支持 | 4 | [site_rules](src/site_rules.rs)、[reaction](src/reaction.rs)、[events](src/events.rs)、[output](src/output.rs) | [README.md](reports/9cf/README.md) | 点反应和多位点标签，24 组点反应对照通过，独立状态标签 32 组和并行续跑 18 组通过，GUI 声明标签及 80 组接触净计数通过，11 组原版差异见 9db。独立生成及移除标签 44 组、132 个交换点、308 个并行段见 9dd。动态点对 96 组和 288 个并行段见 9de。联动状态 120 组及独立状态与生成移除 128 组见 9df、9dg。9fu 刚体自由及催化切换计数 768 组、2,304 次续跑通过，含共享键标签及 v44。9fv 的 2,592 个分批追加样本与物种数一致 |
| I07 | 初始化、形状、体积排除 | 🟢 待扩大验证 | 10 | [placement](src/placement.rs)、[coordinates](src/coordinates.rs)、[spatial](src/spatial.rs) | [README.md](reports/9cs/README.md) | 三类点和两种接触半径换序的 48 组初始化与 C++ 一致。继续覆盖混合形状 |
| M01 | GSL MT19937 序列和状态 | ✅ 指定范围通过 | 2 | [gsl](src/gsl.rs) | [gsl.rs](tests/gsl.rs) | GSL 文件本身无法验证迭代号，须配套保存 |
| M02 | 向量、矩阵、旋转及特殊函数 | 🟢 待扩大验证 | 13 | [math](src/math.rs)、[angles](src/angles.rs)、[rigid](src/rigid.rs)、[pair](src/pair.rs) | [assembly.rs](tests/assembly.rs) | 数值边界和全部旧数学接口仍需审查 |
| M03 | 复合体、连接图与循环 | 🟢 待扩大验证 | 6 | [complex](src/complex.rs)、[topology](src/topology.rs) | [complexes.rs](tests/complexes.rs) | 扩充大簇多环反复开闭 |
| M04 | 空间分区与邻居次序 | 🟢 待扩大验证 | 4 | [spatial](src/spatial.rs)、[serial_order](src/serial_order.rs) | [README.md](reports/8c938223ce1d/README.md) | 继续覆盖非均匀跨区时的候选顺序 |
| M05 | 三维运动、刚体和平移旋转 | 🟢 待扩大验证 | 4 | [simulation](src/simulation.rs)、[rigid](src/rigid.rs)、[workers](src/workers.rs) | [serial.rs](tests/serial.rs) | 旋转与零旋转点重试各 32 组通过，继续核对不规则刚体和大步长反射 |
| M06 | 球面坐标、距离及传播 | 🟢 待扩大验证 | 5 | [sphere](src/sphere.rs)、[angles/rod](src/angles/rod.rs) | [passed.txt](reports/9cs/passed.txt) | 近极、倾斜捕获、球面成对输运和释放已通过。继续覆盖大型球面簇 |
| M07 | 盒状边界与跨度检查 | 🟢 待扩大验证 | 13 | [rigid](src/rigid.rs)、[assembly](src/assembly.rs) | [passed.txt](reports/9cs/passed.txt) | 多壁往返、上下壁附近的刚体结合、不可行转动回退通过。9ek 混合位点的盒壁反射复核 6 例。继续覆盖大跨度刚体 |
| M08 | 球面反射 | 🟢 待扩大验证 | 6 | [sphere](src/sphere.rs)、[assembly](src/assembly.rs) | [complexes.rs](tests/complexes.rs) | 旋转多点刚体和多直径反射通过，半径 1 时位移 ±4000.25 均复核。继续覆盖不规则多体 |
| M09 | 隔室反射与跨膜反应 | 🟡 部分支持 | 9 | [compartment](src/compartment.rs) | [coupled.rs](tests/coupled.rs) | 两侧成键和整体反射、14 例穿越后再结合已验证，双侧竞争 24 组已核验，保留 #87 三例差异，32 组并发对照有 14 组同一步竞争结合与穿越。9ef 的两组各 32 例覆盖辅助状态重置和穿越后切换，后者使用 #167 诊断参考。9fr 支持单独穿越及调整反应顺序 #217，原版 128 条和 #167 诊断版 160 条轨迹通过。9fs 修复 #218、#219，5 种小型模板的 240 组和 720 次续跑通过。9fx 的原版计数参考 22/32，#167 诊断版 192/192 |
| R01 | 沿纤维的一维相遇与扫掠 | 🟡 部分支持 | 5 | [pair/fiber](src/pair/fiber.rs)、[binding](src/binding.rs) | [fiber_tests.rs](src/pair/fiber_tests.rs) | 三类型竞争 72 组、交换 112 项通过，保留混合快速解离 15 组差异，独立平行纤维 48 组及 80 项交换通过，近邻独立纤维 48 组通过，跨纤维再结合对照 168 组含 8 条换轨轨迹 |
| R02 | 三维反应概率与历史权重 | 🟢 待扩大验证 | 4 | [pair](src/pair.rs)、[binding](src/binding.rs) | [pair.rs](tests/pair.rs) | 跨方向历史恢复及不同扩散系数质心对照通过，跟踪极高速率下的尾部误差 |
| R03 | 二维反应积分、表和重加权 | 🟢 待扩大验证 | 14 | [plane](src/plane.rs)、[pair](src/pair.rs) | [pair.rs](tests/pair.rs) | 检验极端扩散率和历史归一值 |
| R04 | 多重接触、条件选择及环化 | 🟢 待扩大验证 | 9 | [selection](src/selection.rs)、[binding](src/binding.rs)、[site_rules](src/site_rules.rs)、[assembly](src/assembly.rs) | [passed.txt](reports/9cs/passed.txt) | 正反方向的条件组合、开环、竞争和双环释放通过。继续覆盖多环同时打开 |
| R05 | 结合几何和守恒检查 | 🟢 待扩大验证 | 30 | [angles](src/angles.rs)、[rigid](src/rigid.rs)、[assembly](src/assembly.rs) | [passed.txt](reports/9cs/passed.txt) | 退化模板、投影拒绝回滚、双向结合和球面旋转通过。继续扩大多体几何范围 |
| R06 | 显式解离与拓扑变化 | 🟢 待扩大验证 | 2 | [binding](src/binding.rs)、[topology](src/topology.rs)、[assembly](src/assembly.rs) | [complexes.rs](tests/complexes.rs) | 9ek 验证同一步其他成员参与结合，随后闭环。扩大多环自然断裂与恢复样本 |
| R07 | 体相、膜及球面状态转变 | 🟡 部分支持 | 8 | [reaction](src/reaction.rs)、[site_rules](src/site_rules.rs)、[assembly](src/assembly.rs) | [coupled.rs](tests/coupled.rs) | 双位点自由及催化切换、串行交换通过，盒内及球内同一步激活并结合 13 组通过，双位点种群对照常规参考匹配 13/24，诊断副本 24/24。游离点接触切换和重试共 144 组通过，方向计数及参考差异见 9cx、9db。9ed 记录 48 次辅助位点切换和 6 次同一步成键。9ee 的多位点种群普通参考 39/96，诊断参考 87/96，保留 #164。9fu 刚体自由及催化切换计数 768 组、2,304 次续跑通过，含共享键标签及 v44 |
| R08 | 有限隐式膜和可逆附着 | 🟡 部分支持 | 12 | [implicit](src/implicit.rs)、[reservoir](src/reservoir.rs)、[pair/surface](src/pair/surface.rs) | [surface.rs](tests/surface.rs) | 9el 验证盒内和球内四类杆共享有限隐式膜，24 组从头运行的 C++ 对照通过。9em 修复 #178 球面虚拟载体投影。9en 核对 14 组零捕获时的释放，保留 #179 原版差异。9eo 双杆接触计数和随机流 32/32 一致，9es 重放解决两例舍入，保留三例几何差异。9ep 先变速再追加 32/32 诊断通过。9eq 核验 #189 串行密度和 #190 球面弧长。9er 核对四类杆 1438 次结合、1166 次释放，修复球面 #192。9es 修复平面 #193，复核载体、分子和位点的绝对坐标。9et 的 16 组停捕在第 5 步全部释放 133 个位点。9eu 的 272 组有限位点竞争解决多类杆的 #195–201，9ev 降低反射偏移引起的末位差异。9ex 和 9ey 修正 #202–205，核验单规则模型 301 个断点。继续验证多类载体、长时解离、复杂曲面及几何限制 |
| R09 | 源、汇、槽位压缩与再生成 | 🟢 待扩大验证 | 8 | [simulation/population](src/simulation/population.rs)、[assembly/population](src/assembly/population.rs)、[turnover](src/turnover.rs) | [turnover.rs](tests/turnover.rs) | 独立亲本生成的 13 次事件和分块续跑通过。9du 追加验证 6,264 次分区亲本生成及 2,942 次边界重试。9dv 核对 390 次移除和 531 次解离撤回。9dw 复核 8,832 次生成及 129 次同时放置冲突。继续核验混合模板和抽样顺序 |
| R10 | 结构重叠与立体排除 | 🟡 部分支持 | 6 | [assembly](src/assembly.rs)、[spatial](src/spatial.rs) | [README.md](reports/16a045d51067/README.md) | 9ek 修复 #177 多位点外部排除，球内 3 例两次拒绝后下一步成功结合。继续检查复合边界 |
| R11 | 复合体碰撞扫掠和重试 | 🟢 待扩大验证 | 9 | [assembly/cluster](src/assembly/cluster.rs)、[rigid](src/rigid.rs) | [README.md](reports/9cs/README.md) | 显式膜和球面 51 组、密集簇 32 组、显式膜自然回退 9 组通过。#114 多锚点回滚和双环释放加入回归，9eo 修复 #180，9eq 的 75 组球面杆簇含 34 组自然回退、284 次调用。保留 #32、#187 的 20 例间距冲突。#185 诊断参考的其余 55 例计数、随机流和回退数一致。9ew 重放 75 组球面簇，55 组无冲突样例与反射对照的计数、随机流和打印坐标一致 |
| O01 | 串行存档与转换 | 🟡 部分支持 | 3 | [checkpoint](src/checkpoint.rs)、[legacy](src/legacy.rs)、[legacy_assembly](src/legacy_assembly.rs)、[export](src/export.rs) | [README.md](reports/567d38852001/README.md) | v24 至 v43 已有原生恢复证据，9ey 的平面单杆保留载体且兼容 v8。9er 核对 72 次球面导入、72 次返回并按 C++ 自读分离 #194。9es 补齐平面 72 次双向交换。9et 的 #194 对照保留读入的复合体中心，144 次固定速率返回精确复现。9eu 复核 314 个断点及两种载体扩散写法。9ej 的 BR1 标记写入模型和接触来源，20 例旧格式歧义可指定写入阶段，9dh 的独立状态与种群规则混合交换 384 个切点通过调整对照，原版保留 #105 和 #106，9cy 的 221 行 GUI 对照、30 组独立移除续跑和 132 对编号与随机状态通过。9ee 确认生成可掩盖移除，缺少 RX1 时无法还原已删除粒子的身份，9ef 的隔室辅助状态 192 次续跑通过，9em 通过 216 次导入、72 次返回和 24 次修正版自读，SA1 保留追加步数。9eo 核对成键后读入 #183，9ep 核对 384 次导入。9fm 球内点追加 64 次交换核对 448 个随机状态。9fo 复核串行网格和 1,024 个随机状态 #215、#216。多锚点未闭合边历史需原生存档 |
| O02 | 组分、二聚体和复合体统计 | 🟢 待扩大验证 | 8 | [output](src/output.rs)、[bonded](src/bonded.rs) | [bonded.rs](tests/bonded.rs) | 核对历史文件的计数列和空系统输出 |
| O03 | 事件、键计数和转移矩阵 | 🟢 待扩大验证 | 8 | [events](src/events.rs)、[transitions](src/transitions.rs) | [bond_events.rs](tests/bond_events.rs) | 核对事件计数溢出、稀少转移和末帧时间 |
| O04 | 坐标、轨迹、结构和下游工具 | 🟡 部分支持 | 9 | [output](src/output.rs)、[output/system](src/output/system.rs)、[bin/nerdss-data/coordinates](src/bin/nerdss-data/coordinates.rs) | [DOWNSTREAM.md](DOWNSTREAM.md) | GUI 盒形和球形自由运动、50 项表单、17 组反应和 83 个并行段、PDB 转换、Octave 三个旋转函数、368 个分段 PSF 及 2,622 份轨迹导入通过。负观测值合并及续跑接缝通过 #156，继续验证反应事件与旧格式消费者 |
| O05 | 诊断输出和失败路径 | 🟡 部分支持 | 12 | [cli](src/cli.rs)、[output](src/output.rs)、[events](src/events.rs) | [serial.rs](tests/serial.rs) | 系统报告、强制事件与失败路径有对照，保留旧版无效果的详细程度参数 |
| P01 | 进程分区、迁移和所有权 | 🟡 部分支持 | 10 | [distributed](src/distributed.rs)、[distributed/local](src/distributed/local.rs)、[distributed/local/resident](src/distributed/local/resident.rs)、[distributed/space](src/distributed/space.rs)、[distributed/space/dynamics](src/distributed/space/dynamics.rs) | [README.md](mpi/README.md) | 多进程候选计算 36 组，动态种群更新 18 组通过，竞争裁决 448 次通过，162 轮种群传输复核，盒内三维分区和单条可逆点反应通过 P7–P11，9dj 多规则运行 132 组，9dk 四粒子竞争 8,192 个种子的 13 个区间达标，保留 A–R 偏差。9dp 核验 5,610 次独立状态变化和 780 个 v2 分片，9dq 的 132 组状态配对与类型对照一致。9dr 核对 192 段共 1,099 次游离及解离联动变化，9ds 的 270 段含 318 次接触切换，9dt 三种双点状态模型的 20 个预设区间达标。9du 验证空间归属端 30,516 次独立生成及 29,320 次移除，9dw 核对 5,039 条跨区新生伙伴历史，9dx 的 32 项动态种群统计达标，9dy 的 639 段减少 29,670 条消息，9ea 验证 288 段多批追加及迁移。9fa 复核 13,858 次成键后移动及 184 次跨区结合迁移解离，9fb 旋转扩散的 17 个预设区间达标。9fc 平面和混合点 264 段，9fd 完成 #206、#207 修正，28 个预设区间通过 27 个，#208 保留原判定，9ff 独立样本 21/21 达标。9fg 轴向点 352 段含 57 次跨区结合迁移解离和 32 次可溶点换轨。9fh 轴向两类模型各 32,768 个种子，28 项通过，独立复验 43 次阈值达到 1 的结合。9fj 球内 352 段含 191 次跨区结合迁移解离，9fk 近壁统计 20/20，9fl 动态粒子 408 段含 5,467 条新粒子跨区接触历史 |
| P02 | 直接读写旧 C++ MPI 进程消息 | 🟡 部分支持 | 2 | [legacy_wire](src/legacy_wire.rs)、[legacy_wire/topology](src/legacy_wire/topology.rs)、[legacy_wire/receiver](src/legacy_wire/receiver.rs)、[legacy_wire/ownership](src/legacy_wire/ownership.rs) | [data.rs](tests/data.rs) | 小端 LP64 消息合并、实时迁移 33 轮和跨区拆分及成键各 12 次通过，混合 MPI 测试与运行中的 C++ 进程直接交换 24 次通过 |
| P03 | 分区输出及合并 | 🟡 部分支持 | 5 | [distributed/space/dynamics/output](src/distributed/space/dynamics/output.rs)、[output/ranks](src/output/ranks.rs)、[bin/nerdss-data/join](src/bin/nerdss-data/join.rs)、[bin/nerdss-data/domains](src/bin/nerdss-data/domains.rs)、[bin/nerdss-data/domains/changes](src/bin/nerdss-data/domains/changes.rs) | [EXCHANGE.md](reports/9cv/EXCHANGE.md) | 分片跨进程数恢复和按编号合并通过，交换计时开关前后 79 对文件一致。9dl 的 60 个分区运行段、414 张表、980 份 CIF 和 26 组拼接通过。9dm 核对 2,245 条逐步事件和取消的解离。9dn 验证 762 份归档及 1,320 份复合体快照。9do 的 96 对稀疏及完整轨迹还原相同事件。9ez 的 77 帧合并坐标按粒子和位点复核。9fe 的 304 对稀疏和完整轨迹还原相同的 6,531 次变化。9fi 轴向 64 对还原 1,578 次变化。9fj 球内 80 对还原 2,152 次变化。旧进程格式继续逐类核对 |
| X01 | C++ 内部依赖与展示辅助 | ⚪ 无需复制实现 | 6 | — | [README.md](README.md) | 不移植第三方 JSON 库实现、宏、计时包装及终端装饰，功能输出由 O04 和 O05 核对 |

## 维护方式

从仓库根目录执行 `python3 -B rust/tools/feature_matrix.py --check` 核验。修改 [功能定义](tools/features.txt) 后去掉 `--check` 重建。程序检查重复、漏项和失效路径。状态和验收范围由人工依据测试更新。
