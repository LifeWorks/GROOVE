# GROOVE 功能迁移矩阵

维护后最近一轮同版回归 [9lf](reports/9lf/README.md) 覆盖 [408 项作业](reports/9lf/decisions.tsv)和 [593 张表](reports/9lf/comparison.tsv)，相对本轮方案有 0 项判定变化。[统计区间](reports/9lf/statistics.tsv)通过 198/199。[P0–P11 作业索引](reports/9lf/priorities.tsv)列出每项的版本、队列和退出状态。下方原始验收表保留 2026-12-22 的 9gc 基线。

下方功能组另列专项结果，版本见对应记录。基线 `8159fc9` 的 278 个文件各有一个主要审查入口，另列两份新增的 C++ 兼容头文件。同一文件可参与多个功能，文件归类仅用于定位。[逐文件清单](FEATURE_MATRIX.tsv)标明来源、Rust 入口和证据。

共 36 个功能组。✅ 指定范围通过 2 组，🟢 待扩大验证 17 组，🟡 部分支持 16 组，🔴 未实现 0 组，⚪ 无需复制实现 1 组。各组工作量差异很大，不按行数或文件数计算完成百分比。

✅ 适用于清单所述测试范围。🟢 表示已有实现和对照，需扩展边界。🟡 仍有已知限制。🔴 需要实现或明确兼容性方案。⚪ 仅排除特定实现细节。🐛 问题独立跟踪，修复后保留原始记录。缺失项的链接是审查背景。

## P0–P11 验收

共同求解器 [`a83097922c79c07b24170c99dc6419d4c9f94691`](reports/9gc/README.md)，[265 个主作业](reports/9gc/queue.tsv)中，253 个退出 0，12 个退出 1。另有 [3 个线程作业](reports/9gc/threads/queue.tsv)、[1 个连续重启作业](reports/9gc/chains/queue.tsv)、[3 个混合作业](reports/9gc/hybrid/queue.tsv)和 [2 个归档复核作业](reports/9gc/review/queue.tsv)。

冻结版本累计提交 314 次。保留 [41 次中断](reports/9gc/attempts/README.md)和 [1 次输出缺失](reports/9gc/absent/README.md)，完成 272 项比较。376 张表中 367 张逐字节匹配，6 张按预定规则匹配。[严格比较](reports/9gc/offset/strict.txt)仍退出 1，另 3 张表的 [8 行变化](reports/9gc/offset/README.md)由 [#237](https://github.com/LifeWorks/GROOVE/issues/237) 修正前后对照复现。

P0–P11 是验收阶段。下方 P01、P02、P03 是源文件分组。同一个作业可以支撑多项验收。查阅[阶段与作业对应表](PRIORITIES.tsv)可找到提交、驱动、队列、退出码和原始表名。

P0 的 319119 核对 GUI、格式和旋转。319242 读取 [92 条输出](reports/9gc/downstream.tsv)。319245 核对 [368 个分段](reports/9gc/segments.tsv)、[PSF](reports/9gc/psf.tsv) 和 [10 个历史断点](reports/9gc/pivots.tsv)。

P7–P11 对应 [#101](https://github.com/LifeWorks/GROOVE/issues/101)。2026-12-22 核对时五项均未勾选。表中结论限定于所列模型，保留所有原版差异。详见[独立重放](reports/9gc/README.md)和[恢复记录](MAINTENANCE_RECOVERY.md)。

| 阶段 | 判定 | 已验证内容 | 适用范围与缺口 |
|---|---|---|---|
| [P0 串行和兼容性](reports/9gc/core.tsv) | 保留差异 | 主输入 23/23，次级 66/68 可运行。四个种子的 92 条打包续跑等同直跑，368 个输出段已复核。旧版分叉另有十个对照断点。 | 两个输入仍受阻。保留 [#80](https://github.com/LifeWorks/GROOVE/issues/80)、[#167](https://github.com/LifeWorks/GROOVE/issues/167)、[#179](https://github.com/LifeWorks/GROOVE/issues/179)、[#181](https://github.com/LifeWorks/GROOVE/issues/181)、[#183](https://github.com/LifeWorks/GROOVE/issues/183)、[#194](https://github.com/LifeWorks/GROOVE/issues/194)、[#222](https://github.com/LifeWorks/GROOVE/issues/222) 和额外标记限制。历史摘要差别见 [#172](https://github.com/LifeWorks/GROOVE/issues/172)。 |
| [P1 可选 Rayon 构建](reports/9gc/packages.sha256) | 范围内通过 | 空 Cargo 缓存离线构建和续跑。解包后用锁定依赖重建串行、Rayon、MPI 与混合程序，四种输出一致。 | 串行根工作区不依赖注册表。可选包的重建需归档依赖及对应工具链。 |
| [P2 共享搜索、距离和运动](reports/9gc/baseline.tsv) | 范围内通过 | 穷举核对网格，含稀疏点、等距和截断值。逆序分块核对随机数和存档，36 组确定性候选与原对照一致。 | 重试、反应选择、小规模直接搜索保留串行顺序。新搜索路径须先核对顺序。 |
| [P3 跨线程数重现](reports/9gc/chains/chain.tsv) | 范围内通过 | 25 个模型各跑 1、2、4 线程。两模型在 1 到 64 线程间做 14 次重启，再按升序、降序连续保存，48 段中 32 段换执行方式。 | 全宽度只覆盖增长与大规模自由运动，另有空块、稀疏网格、距离相等和拒绝重试专项。 |
| [P4 单节点扩展性](reports/9gc/threads/results.tsv) | 已实测 | 65,536 个粒子，串行和七种线程数各五个计时块。核对时间、加速比、效率、资源峰值和输出摘要。 | 仅测独立运动和搜索。结果随节点和调度变化，不外推到整条反应轨迹。 |
| [P5 分区归属与迁移](reports/9gc/traffic.tsv) | 部分支持 | 保留确定性候选、跨区裁决、动态迁移、旧消息互通、空归属区和改进程数的重启对照。 | 确定性执行仍有全局协调。旧进程消息只覆盖已验证布局，实时归属仍需扩大。 |
| [P6 每进程使用 Rayon](reports/9gc/hybrid/summary.tsv) | 范围内通过 | 固定四核对照 1×4、2×2、4×1，21 个重启及 7 次回到纯 MPI。双节点每进程两线程，3 个跨节点续跑。 | 分开报告含启动与输出的耗时和 P11 步内计时。扩展模型时继续验证进程绑定及每节点核数。 |
| [P7 稀疏邻居交换](reports/9gc/idle.tsv) | 范围内通过 | 测试传输与 Open MPI 共用接口。1、2、4 进程的六种模式共 42 轮，含单向、空发送和空参与者。检查来源顺序及错误处理。 | 消息接口稀疏，底层沿用集体路由。另计长度交换和等待时间。 |
| [P8 三维空间分解](reports/9gc/baseline.tsv) | 范围内通过 | 1–16 进程共 93 条进程帧、15 张全局快照、65 个唯一接触。穿面、棱、角，长复合体旋转及多区移动后清除旧副本。 | 几何对照使用预定变换。随机运动及真实反应分别由 P9、P11 覆盖。 |
| [P9 分布式反应决策](reports/9gc/baseline.tsv) | 限定模型通过 | 四个种子的 16 条连续运行，12 条多进程路径均发生跨区成键、同一复合体迁移和解离。逐帧核对双方记录、邻域、归属和守恒。 | 局部提案及投票已覆盖点模型。一般多位点刚体图、任意规则组合仍需扩展，确定性模式另行处理。 |
| [P10 通信、负载与分区输出](reports/9gc/exchange.tsv) | 范围内通过 | 395 个进程步、105 条集体通信汇总、79 对文件。512 个粒子由单区重新分成 128、128、127、129。检查迁移后续跑、空分区和重建。 | 初始化和重启另有全局步骤。负载均衡按边际直方图切分，轴间强相关仍可能偏斜。 |
| [P11 科学验证及扩展性](reports/9gc/review/ensembles.tsv) | 有一项未通过 | 9 份预定方案、11 张输入表，在三种布局下逐行复核。原始判据 185/186，另有两节点强、弱扩展各 18 次。 | 平面组 27/28。[#208](https://github.com/LifeWorks/GROOVE/issues/208) 的混合平面 free_R 仍超限。独立 21/21 保留单独结论。扩展计时限于自由扩散与迁移。 |

## 历史验收记录

[9cv 同版复核](reports/9cv/README.md)覆盖 472 项常规测试、41 张表、两套离线包、输入清单、75 组 Rayon 对照、GUI 导出和 92 组 200 步续跑。另有 69 项物理测试，与常规测试有重合。下表保留每组的适用范围。

1. R01 [多体竞争](reports/dbaf1815b0f3/README.md)保留 #80 的 15 个快速解离差异。[跨纤维再结合](reports/9bz/README.md)已通过 168 组对照。
2. I05 [多次变速](TESTING.md#ordered-restart-changes)和[双位点追加](reports/9cd/README.md)。O01 分开验证原生、串行和进程消息。查阅[存档审查](ARCHIVE_AUDIT_2026-12-19.md)和[版本对照](CHECKPOINT_MATRIX.md)。
3. P01、P03 已验证[分布式竞争选择](reports/9cd/README.md)，已复核[消息量](reports/9cg/README.md)和[P7 邻居交换](reports/9ch/README.md)，另见[分项计时](reports/9cv/EXCHANGE.md)及[P8–P11 同版对照](reports/9cv/README.md)。P02 已实现[离线接收合并](mpi/README.md#applying-a-sequence-of-sends)、[进程间迁移](reports/9bp/README.md)和[混合进程回传](reports/9co/README.md)。
4. 参见[独立状态标签](reports/9cq/README.md)、[种群串行交换](reports/9cp/README.md)、[双位点种群更新](reports/9cn/README.md)、[交替变速](reports/9cm/README.md)、[同版回归和显式膜重试](reports/9ce/README.md)、[多伙伴竞争](reports/9ca/README.md)及[隔室对照](reports/9cc/README.md)。保留 #87 的三例差异。

## 按功能审查

各行的范围链接到主要对照。专项可能早于或晚于上方同版回归。历史证据不替代当前版本的判定。

| 编号 | 范围 | 状态 | 基线文件数 | Rust 入口 | 已核对范围 | 保留差异或下一项 |
|---|---|---|---:|---|---|---|
| I01 | [命令行、串行执行和调度](tests/schedule.rs) | 🟡 部分支持 | 4 | [cli](src/cli.rs)、[simulation](src/simulation.rs)、[output](src/output.rs) | 原开关、分段调度、追加后的续跑 | 旧串行文件须显式导入。MPI 不能从原进程文件自动恢复 |
| I02 | [数组、布尔、注释和输入段](tests/serial.rs) | ✅ 指定范围通过 | 3 | [input](src/input.rs) | 数组、布尔值、注释和输入段的正反例 | 保留错误分隔符的拒绝对照 |
| I03 | [模型、模板与 BNGL 语法](tests/inventory.rs) | 🟡 部分支持 | 11 | [input](src/input.rs)、[reaction](src/reaction.rs)、[site_rules](src/site_rules.rs) | 13 个默认例外中 5 个为备份，6 个带参数可运行，[9he](reports/9he/README.md) 修正清单版本选择 | 独立 newRates.inp 需要原模型，clathrin_pioneer 仍受阻 |
| I04 | [反应与状态编译](reports/9he/README.md) | 🟡 部分支持 | 11 | [reaction](src/reaction.rs)、[site_rules](src/site_rules.rs) | [9ft](reports/9ft/README.md) 交错编号和双向声明。[9he](reports/9he/README.md) 对 256 条整分子增减历史核对位点排列。[9hm](reports/9hm/README.md)、[9hn](reports/9hn/README.md) 复核催化通道，[9ht](reports/9ht/README.md)、[9hu](reports/9hu/README.md)、[9hw](reports/9hw/README.md) 覆盖两种刚体或点产物共用状态或移除声明，[9ie](reports/9ie/README.md) 六种顺序交错移除与两个状态变化，[9im](reports/9im/README.md) 非联动的逆转换与多伙伴结合 216 组，[9iy](reports/9iy/README.md) 刚体增减时允许两个端点各自联动解离，[9ja](reports/9ja/README.md) 允许同一产物的正反向条件通道共用解离动作，[9jh](reports/9jh/README.md) 双位点无状态增减 80 组及 160 个原生切点，[9ji](reports/9ji/README.md) 至 [9jk](reports/9jk/README.md) 三模板指定一种增减、96 组及 192 个原生切点，[9jr](reports/9jr/README.md) 允许两种模板分别生成和移除，[9jt](reports/9jt/README.md) 六个方向共 192 个原生切点，[9jy](reports/9jy/README.md) 支持多个不同模板各自移除，[9jz](reports/9jz/README.md) 覆盖有无生成、共享标签和独立条件，[9kb](reports/9kb/README.md) 至 [9kc](reports/9kc/README.md) 支持按声明顺序生成两或三种可溶模板，[9kv](reports/9kv/README.md) 双位点条件行可沿用首行几何与观察标签，[9kx](reports/9kx/README.md) 新增刚体产物可共用父模型的联动状态声明。[9la](reports/9la/README.md) 支持两批追加引用已有刚体位点的游离变化，拒绝竞争规则。[9ln](reports/9ln/README.md) 支持多个催化模板在同一显式平面位点发生转换，[9lp](reports/9lp/README.md) 保留全部声明顺序 | 扩展多伙伴、多产物和多种模板的组合声明 |
| I05 | [续跑、追加和速率替换](tests/rate_restart.rs) | 🟡 部分支持 | 3 | [checkpoint](src/checkpoint.rs)、[input](src/input.rs)、[reaction](src/reaction.rs) | [9hd](reports/9hd/README.md)、[9hi](reports/9hi/README.md) 及 [9hm](reports/9hm/README.md)–[9hp](reports/9hp/README.md) 对照连续变速、跨执行方式续跑和分区重启。[9fw](reports/9fw/README.md) 核对多批追加，[9hw](reports/9hw/README.md) 检查前中后声明和倒序单拷贝恢复，[9hy](reports/9hy/README.md) 催化父模型两次追加与变速 384 组，[9ia](reports/9ia/README.md) 并行切换 1,664 段，[9iv](reports/9iv/README.md) 刚体分区交错追加和变速 64 段、224 个存档，[9ix](reports/9ix/README.md) 种群与结合同时变速 108 段、240 个存档，[9jp](reports/9jp/README.md) 扩至三种竞争模板、四次调速和 108 次变更进程布局的重放，[9jr](reports/9jr/README.md) 分开增减模板后重放 216 次，[9ka](reports/9ka/README.md) 两种移除速率的四阶段调速覆盖 432 段、960 个存档，[9kd](reports/9kd/README.md) 多来源四次变速后从 108 个切点重放 324 次，[9kf](reports/9kf/README.md) 追加种群规则并复核 24 个原生及 RX1 前缀，[9kh](reports/9kh/README.md) 种群变化后按批次追加，覆盖空种群与原生 v48、RX1 的 RA1 编号记录，[9kx](reports/9kx/README.md) 两次追加与两次变速交错，120 组各从 5 个原生和 4 个串行切点恢复。[9la](reports/9la/README.md) 旧模板新增状态变换，[9lc](reports/9lc/README.md) 至 [9le](reports/9le/README.md) 三种显式膜同一步两次变速。[9li](reports/9li/README.md) 两对穿越独立速率和常驻组分解离。[9lp](reports/9lp/README.md) 核对 120 次显式膜原版导入及 240 次返回。[9ly](reports/9ly/README.md) 一次与分批追加显式膜催化模板，660 次原生和 660 次串行续跑相同。[9ma](reports/9ma/README.md) 修正 [#347](https://github.com/LifeWorks/GROOVE/issues/347)，平面催化及隐式杆追加继承或替换转移周期 | 保留 [#214](https://github.com/LifeWorks/GROOVE/issues/214)、[#255](https://github.com/LifeWorks/GROOVE/issues/255) 窄域对照和 [#234](https://github.com/LifeWorks/GROOVE/issues/234) 原版写出歧义，扩大追加模型类型 |
| I06 | [可观测量和反应标签](reports/9fy/README.md) | 🟡 部分支持 | 4 | [site_rules](src/site_rules.rs)、[reaction](src/reaction.rs)、[events](src/events.rs)、[output](src/output.rs) | 480 组有符号种群计数、960 次 RX1 回读。[9hn](reports/9hn/README.md) 核对独立标签与共享总数。[9la](reports/9la/README.md) 核对两批状态计数和重试，[9le](reports/9le/README.md) 区分无标签和缺输出。[9lq](reports/9lq/README.md) 保留后声明结合规则之前已触发的显式膜转换计数 | 扩展多规则交叠标签，保留 [9db](reports/9db/README.md) 的原版差异 |
| I07 | [初始化、形状、体积排除](reports/9cs/README.md) | 🟢 待扩大验证 | 10 | [placement](src/placement.rs)、[coordinates](src/coordinates.rs)、[spatial](src/spatial.rs) | 三类点和两种接触半径换序，48 组初始化与原版一致 | 扩大混合形状与靠壁放置 |
| M01 | [GSL MT19937 序列和状态](tests/gsl.rs) | ✅ 指定范围通过 | 2 | [gsl](src/gsl.rs) | MT19937 序列、写出、读回及继续抽样 | 使用配套步号，GSL 文件单独无法确定当前步 |
| M02 | [向量、矩阵、旋转及特殊函数](tests/assembly.rs) | 🟢 待扩大验证 | 13 | [math](src/math.rs)、[angles](src/angles.rs)、[rigid](src/rigid.rs)、[pair](src/pair.rs) | 方向、投影、旋转和精度对照 | 扩大特殊函数极值及旧数学接口的对照 |
| M03 | [复合体、连接图与循环](tests/complexes.rs) | 🟢 待扩大验证 | 6 | [complex](src/complex.rs)、[topology](src/topology.rs) | 多环、平行边、拆分和压缩后的连接 | 扩大大簇多环的反复开闭 |
| M04 | [空间分区与邻居次序](reports/8c938223ce1d/README.md) | 🟢 待扩大验证 | 4 | [spatial](src/spatial.rs)、[serial_order](src/serial_order.rs) | 网格与穷举顺序、跨区候选核对 | 扩展非均匀分区和长复合体候选顺序 |
| M05 | [三维运动、刚体和平移旋转](tests/serial.rs) | 🟢 待扩大验证 | 4 | [simulation](src/simulation.rs)、[rigid](src/rigid.rs)、[workers](src/workers.rs) | 带旋转和零旋转点重试各 32 组。[9gc](reports/9gc/README.md) 复核 64 线程连续重启 | 扩大不规则刚体和大步长反射 |
| M06 | [球面坐标、距离及传播](reports/9cs/passed.txt) | 🟢 待扩大验证 | 5 | [sphere](src/sphere.rs)、[angles/rod](src/angles/rod.rs) | 近极、倾斜捕获、球面输运和释放 | 扩大大型球面簇覆盖 |
| M07 | [盒状边界与跨度检查](reports/9cs/passed.txt) | 🟢 待扩大验证 | 13 | [rigid](src/rigid.rs)、[assembly](src/assembly.rs) | 多壁往返、上下壁成键和转动回退。[9ek](reports/9ek/README.md) 核对混合位点 6 例，[9jm](reports/9jm/README.md) 盒内可溶刚体增减 60 组逐帧一致 | 继续检查大跨度刚体 |
| M08 | [球面反射](tests/complexes.rs) | 🟢 待扩大验证 | 6 | [sphere](src/sphere.rs)、[assembly](src/assembly.rs) | 旋转多点刚体和多直径反射，含半径 1 时的 ±4000.25 位移，[9jm](reports/9jm/README.md) 球内可溶刚体创建 60 组及七位点对照通过 | 扩大不规则多体 |
| M09 | [隔室反射与跨膜反应](reports/9kp/README.md) | 🟡 部分支持 | 9 | [compartment](src/compartment.rs) | [9hf](reports/9hf/README.md)、[9hh](reports/9hh/README.md) 核对穿越与同侧结合的速率调整。[#237](https://github.com/LifeWorks/GROOVE/issues/237) 修正后 168 条历史、1,272 帧一致。[9je](reports/9je/README.md) 96 组多体穿越。[9ko](reports/9ko/README.md) 近壁竞争 192 组，62 步双向穿越。[9kp](reports/9kp/README.md) 原生和双向交换各 1,728 个切点通过，导入 16 条坐标差至多 0.000001 nm。[9lg](reports/9lg/README.md) 至 [9li](reports/9li/README.md) 共 60 组双通道穿越，四模板 24 次原版导入，含六模板共 120 次原版返回。[9lj](reports/9lj/README.md) 和 [9lk](reports/9lk/README.md) 核对两条通道、跨分区结合和重分区后的穿越记录。[9ll](reports/9ll/README.md) 四个可穿越粒子和两个常驻粒子共 22 项区间通过 | 保留 [#87](https://github.com/LifeWorks/GROOVE/issues/87) 三例和 [#167](https://github.com/LifeWorks/GROOVE/issues/167) 原版差异，扩大多步穿越与多组分结合 |
| R01 | [沿纤维的一维相遇与扫掠](reports/9bz/README.md) | 🟡 部分支持 | 5 | [pair/fiber](src/pair/fiber.rs)、[binding](src/binding.rs) | 跨纤维再结合 168 组，含 8 条换轨。[9fh](reports/9fh/README.md) 分区轴向和混合模型 28/28，[9jf](reports/9jf/README.md) 复核 4,160 步和 918 个导入时刻，13 例保留键、2 例仅恢复位移。[9jg](reports/9jg/README.md) 三轨及双轨 192 组含 86 次双向换轨。[9kr](reports/9kr/README.md) 双可溶伙伴每轨双位点 192 组原生恢复一致，含 175 次换轨 | 保留 [#80](https://github.com/LifeWorks/GROOVE/issues/80) 混合快速解离 15 例和多轨竞争 29 例。[9kt](reports/9kt/README.md) 前一帧导入后 616 帧一致，冲突帧 29 次拒绝，后一帧导入的 558 帧均已分歧 |
| R02 | [三维反应概率与历史权重](tests/pair.rs) | 🟢 待扩大验证 | 4 | [pair](src/pair.rs)、[binding](src/binding.rs) | 跨方向历史恢复、不同扩散系数下的质心 | 跟踪极高速率的尾部误差 |
| R03 | [二维反应积分、表和重加权](reports/9hr/README.md) | 🟢 待扩大验证 | 14 | [plane](src/plane.rs)、[pair](src/pair.rs) | [9hq](reports/9hq/README.md) 中等速率直接积分 348/352。[9hs](reports/9hs/README.md) 高倍率原版直接积分 352/352，最大绝对差小于 2.873 × 10⁻⁶。[9hr](reports/9hr/README.md) 三组独立积分共 1,056/1,056，最大绝对差低于 1.126 × 10⁻¹⁰。[9jq](reports/9jq/README.md) 原始速率 16 次返回和 112 个随机数状态一致，286 个新索引通过 | 保留 [#222](https://github.com/LifeWorks/GROOVE/issues/222) 原版整表耗时、[#229](https://github.com/LifeWorks/GROOVE/issues/229) 负值、[#243](https://github.com/LifeWorks/GROOVE/issues/243) 正值偏差及 [#208](https://github.com/LifeWorks/GROOVE/issues/208) 统计结果 |
| R04 | [多重接触、条件选择及环化](reports/9cs/passed.txt) | 🟢 待扩大验证 | 9 | [selection](src/selection.rs)、[binding](src/binding.rs)、[site_rules](src/site_rules.rs)、[assembly](src/assembly.rs) | 正反方向条件组合、开环、竞争及双环释放 | 扩大多环同时打开 |
| R05 | [结合几何和守恒检查](reports/9cs/passed.txt) | 🟢 待扩大验证 | 30 | [angles](src/angles.rs)、[rigid](src/rigid.rs)、[assembly](src/assembly.rs) | 退化模板、投影拒绝回滚、双向结合及球面旋转 | 扩大多体结合的几何覆盖 |
| R06 | [显式解离与拓扑变化](tests/complexes.rs) | 🟢 待扩大验证 | 2 | [binding](src/binding.rs)、[topology](src/topology.rs)、[assembly](src/assembly.rs) | [9ek](reports/9ek/README.md) 核对同一步其他成员结合后闭环 | 扩大多环自然断裂和恢复样本 |
| R07 | [体相、膜及球面状态转变](reports/9hn/README.md) | 🟡 部分支持 | 8 | [reaction](src/reaction.rs)、[site_rules](src/site_rules.rs)、[assembly](src/assembly.rs) | [9hm](reports/9hm/README.md) 原版返回 192 条。[9hn](reports/9hn/README.md) 交错声明 2,992 帧。[9ho](reports/9ho/README.md) 并行续跑 21,072 份文件一致。[9ht](reports/9ht/README.md) 刚体双伙伴 144 组、[9hw](reports/9hw/README.md) 点切换 96 组和 [9ib](reports/9ib/README.md) 膜上与混合点 48 组通过，[9ic](reports/9ic/README.md) 分区续跑 384 段，[9id](reports/9id/README.md) 核对删除后的状态抽样，[9im](reports/9im/README.md) 含 30 次恢复后当步成键，[9in](reports/9in/README.md) 和 [9io](reports/9io/README.md) 覆盖 1,880 段分区执行及逆变化，[9iy](reports/9iy/README.md) 144 组增减与催化开关，[9ja](reports/9ja/README.md) 双伙伴 144 组，[9jb](reports/9jb/README.md) 已成键时切换辅助状态 120 段，[9ji](reports/9ji/README.md) 三模板按辅助位点状态移除，[9jj](reports/9jj/README.md) 与 [9jk](reports/9jk/README.md) 分列原版和诊断结果，[9jt](reports/9jt/README.md) 不同种类新生和移除时保留原始与新增成员各自的状态，[9jz](reports/9jz/README.md) 两类状态选择和同类新生移除，原生及 RX1 各 192 次恢复，[9kc](reports/9kc/README.md) 新生状态和选择性移除在 144 个开局各做两次恢复，[9kv](reports/9kv/README.md) 省略重复几何的 144 组催化反应和 120 段分区续跑与完整输入一致，[9kx](reports/9kx/README.md) 两种新伙伴可触发同一催化动作。[9la](reports/9la/README.md) 复核球内重试后的状态与位置，[9le](reports/9le/README.md) 复核已转换的显式平面位点。[9lp](reports/9lp/README.md) 复核多催化体的独立、共用和省略标签，[9lq](reports/9lq/README.md) 保留与结合共用的转换计数。[9ls](reports/9ls/README.md) 两个催化模板对同一位点竞争，36 例均只转换一次。[9lx](reports/9lx/README.md) 首次追加前的平面转换只计入原催化模板一次，[9ly](reports/9ly/README.md) 120 次原版导入和 240 次返回通过 | 保留 [#164](https://github.com/LifeWorks/GROOVE/issues/164) 及 [9ee](reports/9ee/README.md) 的多位点种群差异。扩大表面和多伙伴状态组合 |
| R08 | [有限隐式膜和可逆附着](reports/9ey/README.md) | 🟡 部分支持 | 12 | [implicit](src/implicit.rs)、[reservoir](src/reservoir.rs)、[pair/surface](src/pair/surface.rs) | [9eu](reports/9eu/README.md) 复核有限位点竞争，[9ey](reports/9ey/README.md) 单规则模型 301 个断点 | 保留 [#179](https://github.com/LifeWorks/GROOVE/issues/179)、[#181](https://github.com/LifeWorks/GROOVE/issues/181)、[#183](https://github.com/LifeWorks/GROOVE/issues/183)、[#194](https://github.com/LifeWorks/GROOVE/issues/194) 的原版对照。扩大多类载体与复杂曲面 |
| R09 | [源、汇、槽位压缩与再生成](reports/9hi/README.md) | 🟢 待扩大验证 | 8 | [simulation/population](src/simulation/population.rs)、[assembly/population](src/assembly/population.rs)、[turnover](src/turnover.rs) | 192 条单向变速历史。[9hk](reports/9hk/README.md)、[9hl](reports/9hl/README.md) 核对亲本生成与移除。[9hp](reports/9hp/README.md) 覆盖解离与游离移除 | 扩大混合模板、放置冲突和抽样顺序 |
| R10 | [结构重叠与立体排除](reports/9ek/README.md) | 🟡 部分支持 | 6 | [assembly](src/assembly.rs)、[spatial](src/spatial.rs) | [#177](https://github.com/LifeWorks/GROOVE/issues/177) 多位点外部排除，球内 3 例两次拒绝后下一步结合 | 继续覆盖复合边界与不规则形状 |
| R11 | [复合体碰撞扫掠和重试](reports/9ew/README.md) | 🟢 待扩大验证 | 9 | [assembly/cluster](src/assembly/cluster.rs)、[rigid](src/rigid.rs) | 显式膜和球面 51 组、密集簇 32 组、自然回退 9 组。[9ew](reports/9ew/README.md) 重放 75 组球面杆簇，[9ke](reports/9ke/README.md) 修复 [#308](https://github.com/LifeWorks/GROOVE/issues/308) 球内可溶刚体的兼容解离位移，复核 28,998 个中心和位点。[9ls](reports/9ls/README.md) 并发接触逐步检查 1,080 行，转换后沿用接触列表形成时的半径 | 保留 [#32](https://github.com/LifeWorks/GROOVE/issues/32)、[#187](https://github.com/LifeWorks/GROOVE/issues/187) 的 20 例间距冲突，分列 [#185](https://github.com/LifeWorks/GROOVE/issues/185) 诊断参考与原版 |
| O01 | [串行存档与转换](CHECKPOINT_MATRIX.md) | 🟡 部分支持 | 3 | [checkpoint](src/checkpoint.rs)、[legacy](src/legacy.rs)、[legacy_assembly](src/legacy_assembly.rs)、[export](src/export.rs) | 原生到 v47。[9hw](reports/9hw/README.md) 原生与导出回读各 192 组，156 组有完整 C++ 参考。[9hn](reports/9hn/README.md)、[9hp](reports/9hp/README.md) 重放 13,664 份分区文件。[9ie](reports/9ie/README.md) 核对 72 次双向交换，首步旧伙伴编号可唯一还原时恢复，[9iz](reports/9iz/README.md) 双位点 RX1 的诊断回传 144/144，标准回传 48/144。[9le](reports/9le/README.md) 复核显式膜旧接触、v49 和转换前的原版记录。[9lh](reports/9lh/README.md)、[9li](reports/9li/README.md) 多组 TX1 声明、常驻标志与两次变速，保留 [#335](https://github.com/LifeWorks/GROOVE/issues/335) | 保留 RX1、TX1 等额外标记要求。多锚点未闭合边历史需原生存档 |
| O02 | [组分、二聚体和复合体统计](tests/bonded.rs) | 🟢 待扩大验证 | 8 | [output](src/output.rs)、[bonded](src/bonded.rs) | 快照调度、并行边、局部编号和原版逐帧读取 | 继续复核历史计数列及空系统输出 |
| O03 | [事件、键计数和转移矩阵](tests/bond_events.rs) | 🟢 待扩大验证 | 8 | [events](src/events.rs)、[transitions](src/transitions.rs) | 同时事件、反向位点、共享载体变化及绝对调度。[9ma](reports/9ma/README.md) 追加两种表面模板时保留指定周期，覆盖首次变速和重复续算 | 扩大稀少转移与末帧时间对照 |
| O04 | [坐标、轨迹、结构和下游工具](DOWNSTREAM.md) | 🟡 部分支持 | 9 | [output](src/output.rs)、[output/system](src/output/system.rs)、[bin/nerdss-data/coordinates](src/bin/nerdss-data/coordinates.rs) | GUI、PDB、Octave、分段 PSF 和 2,622 份轨迹导入。[9gc](reports/9gc/README.md) 复核 368 段输出，[9iw](reports/9iw/README.md) 核对刚体增减后的跳帧坐标和反应端点，[9ji](reports/9ji/README.md) 支持位点数不同的固定伙伴和指定增减类型 | 扩大反应事件与旧格式下游工具的联测 |
| O05 | [诊断输出和失败路径](tests/serial.rs) | 🟡 部分支持 | 12 | [cli](src/cli.rs)、[output](src/output.rs)、[events](src/events.rs) | 系统报告、强制事件和失败路径 | 保留原版无效果的详细程度选项，扩展错误输出对比 |
| P01 | [进程分区、迁移和所有权](reports/9ii/README.md) | 🟡 部分支持 | 10 | [distributed](src/distributed.rs)、[distributed/local](src/distributed/local.rs)、[distributed/local/resident](src/distributed/local/resident.rs)、[distributed/space](src/distributed/space.rs)、[distributed/space/dynamics](src/distributed/space/dynamics.rs)、[distributed/space/assemblies](src/distributed/space/assemblies.rs) | [9gc](reports/9gc/README.md) 复核 P7–P11。[9hn](reports/9hn/README.md)、[9hp](reports/9hp/README.md)、[9hv](reports/9hv/README.md) 交错变速、移除和多伙伴各 256 段。[9hx](reports/9hx/README.md) 确定性执行 588 段，[9hz](reports/9hz/README.md) 追加重分区 896 段，[9ic](reports/9ic/README.md) 膜上切换与变速 384 段。[9ih](reports/9ih/README.md)、[9ii](reports/9ii/README.md) 固定三维多位点刚体分区、迁移、跨进程数续跑、竞争伙伴和转移矩阵共 35 段 MPI 与混合并行对照，[9il](reports/9il/README.md) 两接触组 8,192 个配对种子的 13 个区间达标，[9ip](reports/9ip/README.md) 两次重算均只计一次成键，[9iq](reports/9iq/README.md) 变速 90 段，[9is](reports/9is/README.md) 三版双节点 108 次运行，[9it](reports/9it/README.md) 六种几何 1,584 段追加恢复对照，[9iu](reports/9iu/README.md) 分层切分 450 个进程步，[9iv](reports/9iv/README.md) 分区追加两个刚体模板、四种布局 64 段，[9iw](reports/9iw/README.md) 单模板增减 60 段和 310 份分区存档，[9ix](reports/9ix/README.md) 增减与变速 108 段，[9jd](reports/9jd/README.md) 催化解离、生成和按状态移除 216 段，[9jh](reports/9jh/README.md) 双位点 36 段及 18 段重放，[9ji](reports/9ji/README.md) 三模板增减 144 段和 48 段重放，[9jn](reports/9jn/README.md) 核验第三方位点拒绝及 120 段续跑，[9jp](reports/9jp/README.md) 混合刚体变速 216 段及 480 份分区存档，[9jr](reports/9jr/README.md) 不同模板增减 432 段及 960 份分区存档，[9ka](reports/9ka/README.md) 独立核对两类移除的本地决策和事件顺序，[9kd](reports/9kd/README.md) 按模板重建各批编号和独立决策，648 段及 1,440 个存档，[9kg](reports/9kg/README.md) 追加生成和移除规则共 504 段，重放 144 个切点，[9ki](reports/9ki/README.md) 按批次追加并核对 NRAM5，56 个切点各重放 3 次，[9ky](reports/9ky/README.md) 复核 666 个恢复步，[9kz](reports/9kz/README.md) 同一催化动作跨两次追加与 128 段分区执行，核对 448 个切点。[9lb](reports/9lb/README.md) 旧位点新规则每种写法 448 个分区切点。[9lk](reports/9lk/README.md) 在 33 段中核对 38 次穿越和 57 次迁移，含 3 次结合体迁移。[9ll](reports/9ll/README.md) 比较 8,192 个配对种子在 1、2、4 进程及换网格续跑下的结果。[9lt](reports/9lt/README.md) 显式膜和隔室 408 组完整输出对齐，空间分区另审。[9lu](reports/9lu/README.md) 六种显式膜起点逐帧核对一、二、四个空间所有者。[9lv](reports/9lv/README.md) 每组首步跨分区 9 次结合、7 次带键迁移。[9lw](reports/9lw/README.md) 显式膜 16,384 个配对种子、10 项区间全部通过，三种布局样本相同 | 继续扩展多模板种群变化、更多几何与四进程性能，保留 [#208](https://github.com/LifeWorks/GROOVE/issues/208) |
| P02 | [直接读写旧 C++ MPI 进程消息](reports/9co/README.md) | 🟡 部分支持 | 2 | [legacy_wire](src/legacy_wire.rs)、[legacy_wire/topology](src/legacy_wire/topology.rs)、[legacy_wire/receiver](src/legacy_wire/receiver.rs)、[legacy_wire/ownership](src/legacy_wire/ownership.rs) | 离线接收合并，实时迁移 33 轮，跨区拆分和成键各 12 次，混合进程直接交换 24 次。[9lm](reports/9lm/README.md) 在 2 至 4 对进程间连续回传 80 次，受控迁移 744 次，按主副本归属验证 12 轮拆分和重组 | 限小端 LP64 和已知布局。扩大运行时归属与跨语言连续求解 |
| P03 | [分区输出及合并](reports/9gc/README.md) | 🟡 部分支持 | 5 | [distributed/space/dynamics/output](src/distributed/space/dynamics/output.rs)、[output/ranks](src/output/ranks.rs)、[bin/nerdss-data/join](src/bin/nerdss-data/join.rs)、[bin/nerdss-data/domains](src/bin/nerdss-data/domains.rs)、[bin/nerdss-data/domains/changes](src/bin/nerdss-data/domains/changes.rs) | P10 核对分区、空归属、迁移后更换进程数及 79 对计时文件。[9ez](reports/9ez/README.md)、[9fi](reports/9fi/README.md)、[9fj](reports/9fj/README.md) 核对轨迹合并，[9ii](reports/9ii/README.md) 合并多位点刚体位姿、计数、成键记录和转移矩阵。[9iu](reports/9iu/README.md) 四进程对角分布峰值从 512 降至 128，并在 1、2、4、8 进程恢复。[9lj](reports/9lj/README.md) 逐步合并穿越事件并核对稀疏轨迹，[9lk](reports/9lk/README.md) 用三种起点复核。[9lt](reports/9lt/README.md) 36 组跨线程和进程数续跑，直接与分段最终快照一致。[9lu](reports/9lu/README.md) 多催化模板保留区域提交的标签，单模板按当前平面状态统计。[9lv](reports/9lv/README.md) 共 120 组完整合并输出一致，40 组跨网格续跑后缀一致。[9ma](reports/9ma/README.md) 多布局追加 240 对完整输出和 60 条后缀相同 | 继续核对旧进程格式，以及大簇与不规则分布重新分区后的负载 |
| X01 | [C++ 内部依赖与展示辅助](README.md) | ⚪ 无需复制实现 | 6 | — | 第三方 JSON 实现、宏、计时包装及终端装饰不照搬 | 功能输出仍由 O04、O05 核对 |

## 分组历史对照

**I04 反应与状态编译**

双位点状态选择、产物编号、催化解离及双向交换通过，96 组多伙伴竞争、24 组状态相关种群原生续跑通过，第一步诊断参考双向交换通过。新增游离点单向和可逆接触切换及方向计数。[9ed](reports/9ed/README.md) 三至七位点 108 例和 324 次续跑通过。[9eh](reports/9eh/README.md) 新增多行速率 80 例、8 例超限拒绝和 240 次续跑。[9ei](reports/9ei/README.md) 的条件和无条件竞争 120 组、360 次续跑核对通过。[9ft](reports/9ft/README.md) 修复 [#220](https://github.com/LifeWorks/GROOVE/issues/220)，交错编号 160 组、解离切换双向声明顺序 96 组通过。[原始对照](tests/coupled.rs)。

**I05 续跑、追加和速率替换**

体相点追加及变速已覆盖原有生成、移除通道，盒内与球内双位点两轮追加共 48 组通过，宏观与内禀速率交替更新 48 组通过。[9dc](reports/9dc/README.md) 的 136 组接触追加与变速、408 个并行段通过。[9dz](reports/9dz/README.md) 复核分区变速的 360 段和 1,928 次权重更新，[9ea](reports/9ea/README.md) 重放 2,480 个追加点，[9eb](reports/9eb/README.md) 的 200 组关闭与追加次序和 600 个并行段通过。[9ec](reports/9ec/README.md) 扩展到 264 组、792 个确定性并行段和 460 个分区段，核验关闭后重新启用。[9eg](reports/9eg/README.md) 的两次多位点追加共 48 组，96 次原生续跑和 144 次串行交换通过。[9ej](reports/9ej/README.md) 的刚体多次变速 196 组、392 次原生续跑和 980 次串行交换通过。[9ek](reports/9ek/README.md) 的 48 组交错变速与追加共 288 次原生、336 次导入和 96 次 C++ 续跑通过。[9el](reports/9el/README.md) 的 72 组三次膜杆追加和 288 次续跑通过。[9em](reports/9em/README.md) 核验各阶段串行导入和写回，[9en](reports/9en/README.md) 核对膜模型三次变速与两次追加的 64 组次序及 60 个 v40 切点。[9eo](reports/9eo/README.md) 双杆变速与 [9ep](reports/9ep/README.md) 单类分子先变速再追加覆盖 64 组，核验累计释放历史 [#184](https://github.com/LifeWorks/GROOVE/issues/184)。[9et](reports/9et/README.md) 的 192 个变速断点双向复核，原版 46/64，分离 [#179](https://github.com/LifeWorks/GROOVE/issues/179) 和 [#194](https://github.com/LifeWorks/GROOVE/issues/194) 后 64/64。[9fm](reports/9fm/README.md) 球内追加 128 个编辑断点及 288 个分区运行段通过。[9fn](reports/9fn/README.md) 补齐 432 个平面与混合分区段及 16 组混合串行回传 [#212](https://github.com/LifeWorks/GROOVE/issues/212)、[#213](https://github.com/LifeWorks/GROOVE/issues/213)。[9fo](reports/9fo/README.md) 轴向追加 576 段和 48 次回传通过，保留 [#214](https://github.com/LifeWorks/GROOVE/issues/214) 的窄盒例外。[9fq](reports/9fq/README.md) 复核 1,872 段确定性并行编辑及 31,696 个文件。[9fv](reports/9fv/README.md) 验证 144 组多批追加刚体计数。[9fw](reports/9fw/README.md) 复核 1,062 段刚体跨模式续跑及 22,224 个文件。

**I06 可观测量和反应标签**

点反应和多位点标签，24 组点反应对照通过，独立状态标签 32 组和并行续跑 18 组通过，GUI 声明标签及 80 组接触净计数通过，11 组原版差异见 [9db](reports/9db/README.md)。独立生成及移除标签 44 组、132 个交换点、308 个并行段见 [9dd](reports/9dd/README.md)。动态点对 96 组和 288 个并行段见 [9de](reports/9de/README.md)。联动状态 120 组及独立状态与生成移除 128 组见 [9df](reports/9df/README.md)、[9dg](reports/9dg/README.md)。[9fu](reports/9fu/README.md) 刚体自由及催化切换计数 768 组、2,304 次续跑通过，含共享键标签及 v44。[9fv](reports/9fv/README.md) 的 2,592 个分批追加样本与物种数一致。[9fy](reports/9fy/README.md) 覆盖 480 组有符号刚体种群计数和 960 次 RX1 回读。[原始对照](reports/9cf/README.md)。

**M09 隔室反射与跨膜反应**

两侧成键和整体反射、14 例穿越后再结合已验证，双侧竞争 24 组已核验，保留 [#87](https://github.com/LifeWorks/GROOVE/issues/87) 三例差异，32 组并发对照有 14 组同一步竞争结合与穿越。[9ef](reports/9ef/README.md) 的两组各 32 例覆盖辅助状态重置和穿越后切换，后者使用 [#167](https://github.com/LifeWorks/GROOVE/issues/167) 诊断参考。[9fr](reports/9fr/README.md) 支持单独穿越及调整反应顺序 [#217](https://github.com/LifeWorks/GROOVE/issues/217)，原版 128 条和 [#167](https://github.com/LifeWorks/GROOVE/issues/167) 诊断版 160 条轨迹通过。[9fs](reports/9fs/README.md) 修复 [#218](https://github.com/LifeWorks/GROOVE/issues/218)、[#219](https://github.com/LifeWorks/GROOVE/issues/219)，5 种小型模板的 240 组和 720 次续跑通过。[9fx](reports/9fx/README.md) 的原版计数参考 22/32，[#167](https://github.com/LifeWorks/GROOVE/issues/167) 诊断版 192/192。[原始对照](tests/coupled.rs)。

**R01 沿纤维的一维相遇与扫掠**

三类型竞争 72 组、交换 112 项通过，保留混合快速解离 15 组差异，独立平行纤维 48 组及 80 项交换通过，近邻独立纤维 48 组通过，跨纤维再结合对照 168 组含 8 条换轨轨迹。[原始对照](src/pair/fiber_tests.rs)。

**R03 二维反应积分、表和重加权**

[原始对照](tests/pair.rs)。

**R07 体相、膜及球面状态转变**

双位点自由及催化切换、串行交换通过，盒内及球内同一步激活并结合 13 组通过，双位点种群对照常规参考匹配 13/24，诊断副本 24/24。游离点接触切换和重试共 144 组通过，方向计数及参考差异见 [9cx](reports/9cx/README.md)、[9db](reports/9db/README.md)。[9ed](reports/9ed/README.md) 记录 48 次辅助位点切换和 6 次同一步成键。[9ee](reports/9ee/README.md) 的多位点种群普通参考 39/96，诊断参考 87/96，保留 [#164](https://github.com/LifeWorks/GROOVE/issues/164)。[9fu](reports/9fu/README.md) 刚体自由及催化切换计数 768 组、2,304 次续跑通过，含共享键标签及 v44。[原始对照](tests/coupled.rs)。

**R08 有限隐式膜和可逆附着**

[9el](reports/9el/README.md) 验证盒内和球内四类杆共享有限隐式膜，24 组从头运行的 C++ 对照通过。[9em](reports/9em/README.md) 修复 [#178](https://github.com/LifeWorks/GROOVE/issues/178) 球面虚拟载体投影。[9en](reports/9en/README.md) 核对 14 组零捕获时的释放，保留 [#179](https://github.com/LifeWorks/GROOVE/issues/179) 原版差异。[9eo](reports/9eo/README.md) 双杆接触计数和随机流 32/32 一致，[9es](reports/9es/README.md) 重放解决两例舍入，保留三例几何差异。[9ep](reports/9ep/README.md) 先变速再追加 32/32 诊断通过。[9eq](reports/9eq/README.md) 核验 [#189](https://github.com/LifeWorks/GROOVE/issues/189) 串行密度和 [#190](https://github.com/LifeWorks/GROOVE/issues/190) 球面弧长。[9er](reports/9er/README.md) 核对四类杆 1438 次结合、1166 次释放，修复球面 [#192](https://github.com/LifeWorks/GROOVE/issues/192)。[9es](reports/9es/README.md) 修复平面 [#193](https://github.com/LifeWorks/GROOVE/issues/193)，复核载体、分子和位点的绝对坐标。[9et](reports/9et/README.md) 的 16 组停捕在第 5 步全部释放 133 个位点。[9eu](reports/9eu/README.md) 的 272 组有限位点竞争解决多类杆的 [#195](https://github.com/LifeWorks/GROOVE/issues/195)–201，[9ev](reports/9ev/README.md) 降低反射偏移引起的末位差异。[9ex](reports/9ex/README.md) 和 [9ey](reports/9ey/README.md) 修正 [#202](https://github.com/LifeWorks/GROOVE/issues/202)–205，核验单规则模型 301 个断点。继续验证多类载体、长时解离、复杂曲面及几何限制。[原始对照](tests/surface.rs)。

**R09 源、汇、槽位压缩与再生成**

独立亲本生成的 13 次事件和分块续跑通过。[9du](reports/9du/README.md) 追加验证 6,264 次分区亲本生成及 2,942 次边界重试。[9dv](reports/9dv/README.md) 核对 390 次移除和 531 次解离撤回。[9dw](reports/9dw/README.md) 复核 8,832 次生成及 129 次同时放置冲突。继续核验混合模板和抽样顺序。[原始对照](tests/turnover.rs)。

**R10 结构重叠与立体排除**

[原始对照](reports/16a045d51067/README.md)。

**R11 复合体碰撞扫掠和重试**

显式膜和球面 51 组、密集簇 32 组、显式膜自然回退 9 组通过。[#114](https://github.com/LifeWorks/GROOVE/issues/114) 多锚点回滚和双环释放加入回归，[9eo](reports/9eo/README.md) 修复 [#180](https://github.com/LifeWorks/GROOVE/issues/180)，[9eq](reports/9eq/README.md) 的 75 组球面杆簇含 34 组自然回退、284 次调用。保留 [#32](https://github.com/LifeWorks/GROOVE/issues/32)、[#187](https://github.com/LifeWorks/GROOVE/issues/187) 的 20 例间距冲突。[#185](https://github.com/LifeWorks/GROOVE/issues/185) 诊断参考的其余 55 例计数、随机流和回退数一致。[9ew](reports/9ew/README.md) 重放 75 组球面簇，55 组无冲突样例与反射对照的计数、随机流和打印坐标一致。[原始对照](reports/9cs/README.md)。

**O01 串行存档与转换**

v24 至 v44 已有原生恢复证据，[9ey](reports/9ey/README.md) 的平面单杆保留载体且兼容 v8。[9er](reports/9er/README.md) 核对 72 次球面导入、72 次返回并按 C++ 自读分离 [#194](https://github.com/LifeWorks/GROOVE/issues/194)。[9es](reports/9es/README.md) 补齐平面 72 次双向交换。[9et](reports/9et/README.md) 的 [#194](https://github.com/LifeWorks/GROOVE/issues/194) 对照保留读入的复合体中心，144 次固定速率返回精确复现。[9eu](reports/9eu/README.md) 复核 314 个断点及两种载体扩散写法。[9ej](reports/9ej/README.md) 的 BR1 标记写入模型和接触来源，20 例旧格式歧义可指定写入阶段，[9dh](reports/9dh/README.md) 的独立状态与种群规则混合交换 384 个切点通过调整对照，原版保留 [#105](https://github.com/LifeWorks/GROOVE/issues/105) 和 [#106](https://github.com/LifeWorks/GROOVE/issues/106)，[9cy](reports/9cy/README.md) 的 221 行 GUI 对照、30 组独立移除续跑和 132 对编号与随机状态通过。[9ee](reports/9ee/README.md) 确认生成可掩盖移除，缺少 RX1 时无法还原已删除粒子的身份，[9ef](reports/9ef/README.md) 的隔室辅助状态 192 次续跑通过，[9em](reports/9em/README.md) 通过 216 次导入、72 次返回和 24 次修正版自读，SA1 保留追加步数。[9eo](reports/9eo/README.md) 核对成键后读入 [#183](https://github.com/LifeWorks/GROOVE/issues/183)，[9ep](reports/9ep/README.md) 核对 384 次导入。[9fm](reports/9fm/README.md) 球内点追加 64 次交换核对 448 个随机状态。[9fo](reports/9fo/README.md) 复核串行网格和 1,024 个随机状态 [#215](https://github.com/LifeWorks/GROOVE/issues/215)、[#216](https://github.com/LifeWorks/GROOVE/issues/216)。多锚点未闭合边历史需原生存档。[原始对照](reports/567d38852001/README.md)。

**O04 坐标、轨迹、结构和下游工具**

GUI 盒形和球形自由运动、50 项表单、17 组反应和 83 个并行段、PDB 转换、Octave 三个旋转函数、368 个分段 PSF 及 2,622 份轨迹导入通过。负观测值合并及续跑接缝通过 [#156](https://github.com/LifeWorks/GROOVE/issues/156)，继续验证反应事件与旧格式消费者。

**P01 进程分区、迁移和所有权**

多进程候选计算 36 组，动态种群更新 18 组通过，竞争裁决 448 次通过，162 轮种群传输复核，盒内三维分区和单条可逆点反应通过 P7–P11，[9dj](reports/9dj/README.md) 多规则运行 132 组，[9dk](reports/9dk/README.md) 四粒子竞争 8,192 个种子的 13 个区间达标，保留 A–R 偏差。[9dp](reports/9dp/README.md) 核验 5,610 次独立状态变化和 780 个 v2 分片，[9dq](reports/9dq/README.md) 的 132 组状态配对与类型对照一致。[9dr](reports/9dr/README.md) 核对 192 段共 1,099 次游离及解离联动变化，[9ds](reports/9ds/README.md) 的 270 段含 318 次接触切换，[9dt](reports/9dt/README.md) 三种双点状态模型的 20 个预设区间达标。[9du](reports/9du/README.md) 验证空间归属端 30,516 次独立生成及 29,320 次移除，[9dw](reports/9dw/README.md) 核对 5,039 条跨区新生伙伴历史，[9dx](reports/9dx/README.md) 的 32 项动态种群统计达标，[9dy](reports/9dy/README.md) 的 639 段减少 29,670 条消息，[9ea](reports/9ea/README.md) 验证 288 段多批追加及迁移。[9fa](reports/9fa/README.md) 复核 13,858 次成键后移动及 184 次跨区结合迁移解离，[9fb](reports/9fb/README.md) 旋转扩散的 17 个预设区间达标。[9fc](reports/9fc/README.md) 平面和混合点 264 段，[9fd](reports/9fd/README.md) 完成 [#206](https://github.com/LifeWorks/GROOVE/issues/206)、[#207](https://github.com/LifeWorks/GROOVE/issues/207) 修正，28 个预设区间通过 27 个，[#208](https://github.com/LifeWorks/GROOVE/issues/208) 保留原判定，[9ff](reports/9ff/README.md) 独立样本 21/21 达标。[9fg](reports/9fg/README.md) 轴向点 352 段含 57 次跨区结合迁移解离和 32 次可溶点换轨。[9fh](reports/9fh/README.md) 轴向两类模型各 32,768 个种子，28 项通过，独立复验 43 次阈值达到 1 的结合。[9fj](reports/9fj/README.md) 球内 352 段含 191 次跨区结合迁移解离，[9fk](reports/9fk/README.md) 近壁统计 20/20，[9fl](reports/9fl/README.md) 动态粒子 408 段含 5,467 条新粒子跨区接触历史。[原始对照](mpi/README.md)。

**P02 直接读写旧 C++ MPI 进程消息**

[原始对照](tests/data.rs)。

**P03 分区输出及合并**

分片跨进程数恢复和按编号合并通过，交换计时开关前后 79 对文件一致。[9dl](reports/9dl/README.md) 的 60 个分区运行段、414 张表、980 份 CIF 和 26 组拼接通过。[9dm](reports/9dm/README.md) 核对 2,245 条逐步事件和取消的解离。[9dn](reports/9dn/README.md) 验证 762 份归档及 1,320 份复合体快照。[9do](reports/9do/README.md) 的 96 对稀疏及完整轨迹还原相同事件。[9ez](reports/9ez/README.md) 的 77 帧合并坐标按粒子和位点复核。[9fe](reports/9fe/README.md) 的 304 对稀疏和完整轨迹还原相同的 6,531 次变化。[9fi](reports/9fi/README.md) 轴向 64 对还原 1,578 次变化。[9fj](reports/9fj/README.md) 球内 80 对还原 2,152 次变化。旧进程格式继续逐类核对。[原始对照](reports/9cv/EXCHANGE.md)。

## 维护方式

从仓库根目录执行 `python3 -B rust/tools/feature_matrix.py --check` 核验。修改[功能定义](tools/features.txt)或[阶段定义](tools/priorities.txt)后去掉 `--check` 重建。程序核对文件归类、作业终态、求解器版本、补充作业依赖和统计方案。状态和验收范围由人工依据测试更新。
