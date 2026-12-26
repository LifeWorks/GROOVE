# 历史检查点及条件格式审查

## 无原始输入的串行存档

[W01](reports/9wv/README.md) 把当前 C++ 文本档作为模型声明源。输入只有
`-r FILE` 时读取配套随机流，缺失时明确警告并以种子 1 开新流。
有 `-f` 时保留原来的原生 `-r` 和串行 `--import-cpp`。后续原生档用
`--cpp-model FILE -r next/restart.rsdat` 并重复全部追加文件。时间原点
仍用下述 v53 规则。命令见 [README](README.md#continue-from-a-c-archive-without-the-input)。

[366133](reports/9wu/README.md) 用已有 127 份存档逐一保存同一步原生档，
其中 123 份读入。4 份原版无 TX1 的隔室记录缺所选位点、接触半径和墙面参数，
须用匹配的 `-f`。#25 的配套导入仍有效。早期三份样例缺字段见
[#459](reports/9wm/historical.tsv)。保留用户的原始文件，不能从增量文件推测
遗漏值。带 PC1、BR1 的多阶段身份、未记录的自由数等继续按 W11 处理。

## 额外的累计时间记录

#458 从 C++ 文本读入 `currItr` 和 `currSimTime (s)`。若累计秒数不等于旧步号
乘当前步长，则用 v53 保存写入模型、原布局版本、时间原点的步号及秒数，再按
原布局读入其余记录。原点以后的秒数按新步长递增。持续时长不加原点。
普通历史仍按原布局写入。分布式分片清单只在需要时追加 `TIME1`、步号和秒数。
见 [365909](reports/9wi/README.md)、[365997](reports/9wj/README.md) 与
[366022](reports/9wk/README.md)。

## 既有版本

2026-12-21 · 9ep。版本号属于 Rust 原生格式。C++ 串行文件是一份文本和配套的 GSL 随机数状态。旧 C++ MPI 消息不使用该格式。其余版本参见[存档清单](ARCHIVE_AUDIT_2026-12-19.md)和[逐输入核验](reports/567d38852001/audit.tsv)。

| 版本 | 写入条件及恢复语义 | C++ 交换边界 | 直接检查入口 |
|---|---|---|---|
| v1 | 早期独立粒子。无下一编号或连接图，按当前数量建立 ID 游标，升级到当前独立粒子格式 | 无法从旧数据重建未知删除历史。使用原始 fixture，核验升级后中段导出和回读 | [旧文件](tests/fixtures/create_destroy/v1.rsdat) 与 [old_executable_checkpoint_upgrades_and_continues](tests/complexes.rs) |
| v3 | 点对的旧状态保留活跃键和相遇权重，缺少累计计数。以加载步为原点，升级后仍保留该原点 | 缺失的早期事件无从推断。要求完整计数的串行导出会拒绝，并且不建立输出目录 | [旧文件](tests/fixtures/events/partial-v3.txt) 与 [v3_counter_origin_survives_v4_restart](tests/coupled.rs) |
| v8、v22 | 仅有一种可溶分子时变速，保留已占位高度、释放累计数和球面载体 | BR1 指示变速文件。未标记原件按反应表选择，首次增加分子后使用 v11 | [9ep](reports/9ep/README.md) |
| v9、v16、v19 的显式膜变速 | 连续调整反应速率时，有旧接触需要原写入参数则暂用 v49。停止反应清除对应待处理接触，不解除既有键或撤销终态 | BR1 记录变速历史。#330 按模型核对杆的事件计数。#334 在转换前的状态核对已消耗接触，恢复后的位点保持终态 | [9lc](reports/9lc/README.md)、[9le](reports/9le/README.md) 和[测试](tests/coupled/plane_rates.rs) |
| v17 异构模板穿越 | 固定粒子数，按当前模板统计中心与位点总行数，转化后重建自由位点 | TX1 分别记录两方向所选位点，原版输入配对和单档均可恢复。分区描述在两侧位点数不同时分别记录两个宽度 | [9yr](reports/9yr/README.md)、[9yt](reports/9yt/README.md)、[9yu](reports/9yu/README.md) |
| v17、v46 多组分隔室 | 逐个 ID 只能保留原标签或转为自身穿越对的另一标签。常驻组分只能保留原标签。旧接触跨更新采用 v46 | TX1 按反应声明顺序为每对给出两个方向。多组穿越不可省略。每个模板分别验证侧别、穿越资格和编号。追加常驻组分和穿越对时按次序重放所有文件，新通道的两个模板须同时声明 | [9li](reports/9li/README.md)、[9ny](reports/9ny/README.md)、[9ob](reports/9ob/README.md)、[并行](reports/9oc/README.md) |
| v10 | [9eq](reports/9eq/README.md) 共享隐式膜的杆簇要求扫描模式和簇开关一致。两类杆的平面或球面接触，无待处理变速历史 | #183 原始平面存档的双附着水平键若含可解释的高度残差，按实际接触长度校正，质心不动。球面保留 #181 差异 | [9eo](reports/9eo/README.md) |
| v11 | 在 v8、v22、v10 或 v11 上继续追加杆状粒子，保存最近追加步数，保留已有结合、位点顺序及占用 | 按顺序传入所有追加文件。SA1 保存写入模型和追加步数。外部程序丢失标记后可从原生文件或较早的母本重放 | [测试](tests/surface_add.rs)、[9el](reports/9el/README.md)、[9em](reports/9em/README.md) |
| v12 | 独立源汇保留删除抽样顺序。顺序可以省略时仍可能写 v2 | 用 C++ monomer list 恢复抽样顺序，验证连续两次原生拆分。原始退休编号历史另行保留 | [independent 模块](tests/serial.rs) |
| v13 | 点对变速后保存旧模型指纹及当前历史所属核 | 接触转换另由 [PC1](reports/9rb/README.md) 在串行文本中记录写入版本、接触版本及逐条来源。旧文本多解时用 `--cpp-stage N`。混合声明的 [PB1](reports/9rl/README.md) 按需记录跨产物成键顺序。该文本标记也可用于[固定速率](reports/9rm/README.md)，不改变原生版本。仅接受匹配的父模型和速率覆盖。短程比较串行后缀、每步 GSL 和错误输入拒绝 | [four_serial_suffixes_every_rng_and_intermediate_checkpoint](tests/rate_restart.rs) |
| v23 | 多锚点开环后保留仍有效但未投影的端点。再次闭环或端点解离后可返回 v15 | 旧串行记录缺少这一集合。存在历史时保留原生文件，跟踪 [#65](https://github.com/LifeWorks/GROOVE/issues/65) | [restore_after_opening_each_ring_edge](src/assembly/cluster.rs) |
| v24、v45 隔室与种群增减 | 通过存活编号逐项恢复类型、侧别及自由粒子的次序。目标数取输入中的原始拷贝数 | 导出的 TX1 位于几何行末尾，RX1 位于 rMaxLimit 行，在可能的 BR1 之前。保留配套生成器记录和变速文件。独立读取时模型来源标识会不同，续跑状态逐项相同 | [9yi](reports/9yi/README.md)、[9yl](reports/9yl/README.md)、[9yp](reports/9yp/README.md) |
| v24 | 双位点刚体移除，按原抽样顺序保存自由单体 ID | 旧串行文件缺少退休编号时不能还原删减后的原始身份。Rust 导出 RX1 和按顺序排列的槽号 | [9cp](reports/9cp/README.md) |
| v25 | 固定种群独立状态反应，按标签顺序保存累计值 | 需配对的反应标签、计数和随机流。相同起点多条条件转换仍保留原生文件 | [9cq](reports/9cq/README.md) |
| v26 | 单位点可逆反应启用转移表，在 v4 的图、历史和计数后追加每类矩阵、寿命及计时起点 | 无移除的点对支持 C++ 表格、寿命和计时交换，见 [9cy](reports/9cy/README.md)。未开启转移表时继续用 v4 | [GUI 点反应及恢复](tests/gui_pairs.rs) |
| v27 | 启用转移表的点对变速，保留 v13 的父模型信息及 v26 的表格 | 测试结合后切换速率、解离后串行回读和原生续跑。未开启转移表时继续用 v13 | [变速与解离](tests/gui_pairs.rs) |
| v28 | 游离点接触切换，保留上一步相遇核编号 | 方向改变时沿用上一方向的存活权重。仅原生，未启用转移表 | [切换测试](tests/gui_pairs.rs) |
| v29 | v28 及每类转移表 | 同上，含转移矩阵、寿命和起始时刻 | [144 组拆分和 432 个并行段](reports/9cx/README.md) |
| v30、v31 | v28、v29 加按名称排序的接触净计数。反向可以先发生，计数允许为负 | 接触切换使用原生存档。可先导入适用的 C++ 父模型再追加 | [9db](reports/9db/README.md) |
| v32 至 v35 | v28 至 v31 加速率覆盖历史，保留相遇时的核及其所属方向 | 重启时按顺序提供原始输入及全部追加和变速文件 | [9dc](reports/9dc/README.md) |
| v36、v37 | 独立状态变化、生成及移除的有符号计数，v37 另存抽样顺序 | 无 RX1 和 RO1 的旧文件仍有编号和顺序差异 | [9dd](reports/9dd/README.md)、[9dg](reports/9dg/README.md) |
| v38 | 点对生成移除及自由或解离联动状态变化的有符号计数。指纹后附原布局号，原布局内容后按名称写计数 | 文本另由 [PS1](reports/9rx/README.md) 记录共享标签中自由变化的计数。[9ry](reports/9ry/README.md) 从单向自由转换与反向接触转换推断可唯一分解的旧存档。原版双亲本初始化见 #143。旧文件仅在有充分证据时恢复退休编号，保留 RX1 | [9de](reports/9de/README.md)、[9df](reports/9df/README.md) |
| v39 | 固定种群体相刚体变速后，同一步仍有接触历史时记录原始速率模型指纹。下一步恢复 v5、v6 或 v7 | 按顺序重传历次追加及变速文件。串行导出保留 BR1 的写入模型与接触来源指纹。旧文件反应表有歧义时使用 `--cpp-stage N`，原始输入为 0，只计追加物种和变速文件 | [9ej](reports/9ej/README.md) |
| v40 | 共享隐式膜的杆在变速前有仍生效的接触，记录原速率模型。追加物种时另存最近一次追加步数，下一步回到 v10 或 v11 | 串行保留 BR1 及适用时的 SA1。原 C++ 零捕获率会抑制释放，见 #179 | [9en](reports/9en/README.md) |
| v41、v42 | 平面和球面双位点杆的串行对照，指纹后记录原 v10、v11 或 v40 布局。v41 保存载体中心和位点，v42 另存反射后无法精确重算的单杆复合体中心 | 保留 `--serial-neighbors` 和有序变更文件。旧版原生文件继续使用原路径。原版 C++ 自读例外见 #194 | [9er](reports/9er/README.md)、[9es](reports/9es/README.md) |
| v43 | 平面非旋转双位点杆另存共享载体中心与位点 | 保留 v8 的旧读取路径。追加类型后使用适用的新布局 | [9ey](reports/9ey/README.md) |
| v44 | 刚体计数，指纹后带原布局号，末尾按标签顺序写累计值 | 逐步核对状态、生成移除和键共用标签的计数。保留变速时的底层格式 | [9fy](reports/9fy/README.md)、[9ht](reports/9ht/README.md)、[9om 混合初态](reports/9om/README.md) |
| v45 | 整体生成移除的刚体变速后保留相遇来源 | 恢复时重传有序变更。带观测值时使用外层 v44 | [9hd](reports/9hd/README.md) |
| v46 | 隔室内同侧结合在变速后保留旧相遇核 | 允许同一步连续变速。保留模板和变更顺序 | [9hf](reports/9hf/README.md)、[9hh](reports/9hh/README.md) |
| v47 | 启用 `--serial-neighbors` 的点对仅有移除时，若访问次序已改变，指纹后附原布局号，末尾按串行位置附各存活粒子的零起始下标 | 稳定编号仍用于键及相遇记录。恢复单拷贝异类倒序。多拷贝有歧义时须保留 RX1。顺序未变继续写原布局 | [9hw](reports/9hw/README.md)、[删除续跑测试](tests/turnover.rs) |
| v48 | 允许种群变化的刚体追加批次在原布局前另记各批的起始编号。即使全部移除仍保留 | 串行交换保留 RX1 与 RA1。不能从存活数量推算历史起点 | [9kh](reports/9kh/README.md) |
| v49、v50 | 显式膜变速时 v49 保留旧接触来源。单催化位点多次转换的待处理接触可在 v19 或 v49 外加 v50 保留实际概率 | 导入按当前或前一转换核验。相同参数的多个写入阶段可用 `--cpp-stage` 选择 | [9ne](reports/9ne/README.md)、[9ni](reports/9ni/README.md) |
| v51 | 显式膜的混合或面内位移拒绝计数非零时，保留 v9、v16、v19、v49 或 v50 的布局号，四项旧拒绝值后依次写混合、面内。需要独立标签时外层仍用 v44 | 串行存档依次为面内、体相、混合、跨盒，配对时序先列跨盒。20 份原版存档共 35 次混合拒绝完成双重回读 | [9nr](reports/9nr/README.md)、[9ns](reports/9ns/README.md) |

## 独立单位点交换

原生 v2 和 v12 的独立点可以交换空转移表。居中独立点允许单字符状态、亲本生成、来源和移除规则混用。绝对编号按声明顺序，局部编号按各记录组的顺序，见[混合交换](reports/9dh/README.md)。对于有移除的输入，Rust 在串行文本的 RX1 记录中按槽位保留存活编号和下一编号。存在跨类型抽样顺序时，另附 `RO1 数量 槽位序列`。从 e72f9ea 开始，C++ 在读取此记录后会在续跑时同步维护它。没有编号记录的旧文件只能从存活槽位重新编号。见[逐步核对](reports/9cy/identities.tsv)。

## 交换时的使用顺序

1. 保留原始输入、模板、原生文件、相同迭代的随机状态和运行参数。使用与源文件匹配的父模型或覆盖输入。
2. 先查版本和语义，再比较同一模型的直跑、原生拆分、Rust 导出回读、C++ 生成后导入及 C++ 续跑。分别检查存活编号、坐标、图、事件及随机状态。
3. C++ 输出的 XYZ 保留六位小数。另行查看[格式化前的差异](reports/e2e89a33e784/late.tsv)。数值接近仍可能在后续判定相等或临界碰撞时分叉。
4. 只有在具备完整所需字段时才交换。保留未支持模式的拒绝测试，避免伪造已丢失的历史。
