# 串行交换与历史档案判定

2026-12-26 的 W11 对照。入口、版本和证据对应 [O01a–c、R09b](FEATURE_PARITY_AUDIT.md) 以及[原生版本表](CHECKPOINT_MATRIX.md)。本表处理交换问题。模型本身的反应、几何和并行支持范围仍见功能审计。表内支持结论以档案包含恢复所需的物理状态为条件。缺少原始信息的记录保留原样，配套恢复和独立恢复分列。

## 文本内容和命令

[`write_restart`](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/io/write_restart.cpp) 依次写参数、模板、反应、粒子与组、观测量和计数器。[`read_restart`](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/io/read_restart.cpp) 与 [`parse_input_for_a_restart_simulation`](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/parser/parse_input_for_a_restart_simulation.cpp) 读取这些记录并应用追加。写入的初始数量、当前各类型数量和当前总位点数有不同含义。原版在另一个文件保存随机流。[`read_staged` 与 `read_serial`](src/legacy.rs) 选择规则来源并核实记录。[`reconstruct`](src/legacy_model.rs) 从文本构造新的基础声明。[`publish_cpp`](src/export.rs) 写匹配档案。其余按下表分派。

以下示例在仓库根目录使用同一编译版本，输出目录在 `target` 下。先按[构建说明](README.md)准备可执行文件，在 PBS 作业中执行计算。保留每段日志和所有原始档。所有路径变量指向同一步的输入、文本检查点、GSL 文件和对应的原生检查点。按需选择其中一个入口。

```bash
exe=target/release/nerdss-rs
out=$(mktemp -d target/exchange.XXXXXX)
"$exe" -f "$input" --import-cpp "$text" --cpp-rng "$rng" --export-cpp --out "$out/paired"
"$exe" -r "$text" --cpp-rng "$rng" --until "$cut" --export-cpp --out "$out/standalone"
"$exe" -f "$input" -r "$native" --out "$out/native"
"$exe" --cpp-model "$text" -r "$out/standalone/restart.rsdat" --out "$out/continued"
```

最后一行用于独立恢复后仍有剩余步数的原生断点。事先设置 `cut` 为一个晚于存档且早于结束的绝对步数。重复所有必要的 `-a FILE`，保留顺序、模板目录和相同的邻居选项。`--serial-neighbors` 用于原版对照，不能代替生产搜索。无配套随机流时，单档命令会告警并以种子 1 起新流，此结果不作为原轨迹续跑证据。原生文件带流，后续不传 `--cpp-rng`。C++ 对照从隔离目录中的 `restart.dat` 和 `rng_state` 执行 `nerdss -r restart.dat -s 123`，需使用对应的可执行版本。历史隔室采用识别 TX1 的读取器。

## 路径与限制

| 原版记录或功能 | Rust 入口及判定 | 验证证据 |
|---|---|---|
| 当前串行文本、时间、原生旧版本 | [模型重建](src/legacy_model.rs)、[原生恢复](src/checkpoint.rs)。可独立恢复完整文件，重建后以原文本为后续基础。v53 保存非默认时间起点。 | [366133](reports/9wu/archives.tsv) 中 123/127 可独立读取，4 份旧隔室缺 TX1。[366134](reports/9wv/README.md) 六测。[365909](reports/9wi/README.md) 时间。缺原始头字段的三份旧档见 [#459](reports/9wm/historical.tsv)。 |
| 独立点、单体变化、生成与销毁 | [`independent_records` 和 `removal_order`](src/legacy.rs) 按声明顺序写反应和分类型抽样池。带编号可保留退役和新发号。无编号的旧独立点可以重建当前槽位，原始跨类型交错需 RO1。 | [317246–317252](reports/9dh/README.md)、[363937](reports/9ua/outcomes.tsv)、[372229](reports/9abd/372229.log.txt)。 |
| 独立轴向或多位点刚体、状态和可变种群 | [`serial_body_counts`、`restore_unmarked_ids`](src/legacy_body.rs) 和 [`compile_body_edits`](src/input.rs)。初始数对照模板，活体单位按每种质心和位点求和。无编号时仅恢复确定的原位成员、可唯一定位的移位、顺序追加或首步唯一空位。 | [372080、372104、372166](reports/9abd/README.md) 三类各五路。372188 实际创建后独立和配套读档。372215 状态筛选及移除池。[372294、372317](reports/9abe/README.md) 未标记历史及拒绝对照。 |
| 可逆点对、平面和混合接触、纤维、催化标签和自由变化 | [`Points::read`、`import`](src/legacy_pairs.rs)、[接触来源](src/legacy_contact.rs)。保留端点、状态、反向产物、历史及计数。旧尾槽引用只按唯一删除推断。纤维须能由几何识别线。 | [330325](reports/9hw/README.md) 156/156 可比轨迹，192 个原生和 192 个带标记回读。原始严格 120/192 保留。[330387](reports/9ie/README.md) 的 #261，[纤维](reports/9zm/README.md)、[结合取消](reports/9aau/README.md)。 |
| 点反应同时含种群、状态、转移表、共享观测，或存活数归零 | [点规则记录](src/legacy_pairs.rs)、[`check_cpp_export`](src/export.rs)。按历史发号上限核对已消失组的转换。保留分项观测和首次声明顺序。 | [371371](reports/9aay/README.md)、[371489、371547](reports/9aaz/README.md)、[371887、371888](reports/9abb/README.md)。#105、#126 的旧输出另列，未以其代替粒子状态。 |
| 可溶组装、对称位点、条件反应与多次变速 | [`assembly_records`、`check_assembly_records`](src/legacy_assembly.rs)、[`check_serial_assembly`](src/export_assembly.rs)。支持固定及可变种群、同位点不同分子、簇标志、零拷贝声明。保留相同目标的多条有序速率。 | [367011 等](reports/9xf/README.md)、[362314](reports/9ua/outcomes.tsv)、[371635、371664、371714](reports/9aba/README.md)。绑定与释放切点原版回读均一致。 |
| 可溶种群替换与编号 | [`restore_ids`](src/legacy_assembly.rs) 与 [`SerialIds`](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/EXEs/serial_ids.hpp)。新档保留 RX1。旧缺失身份时拒绝猜测。#164 的上游空位访问顺序会改变后一步抽样，Rust 保持编号。 | [317433](reports/9ee/README.md)、[338709、338713、338721](reports/9jx/README.md) 原版 168/336 及诊断版 336/336 分列。[368446](reports/9yo/README.md) 独立访问顺序对照。 |
| 单规则隐式膜、固定膜二聚体、膜杆、旋转球面、游离脂质 | [膜档案](src/legacy_surface.rs)、[组装档案](src/legacy_assembly.rs)。保留已占用位点、剩余容量、载体方位和历史。缺必要方位或未给出外部初始容量时使用原生断点或原输入。 | [366133](reports/9wu/archives.tsv)、[370289](reports/9aak/README.md)、[370455](reports/9aap/README.md)、[372019](reports/9abc/module.txt)。 |
| 间接锚点、双结合体、有条件适配体、三类及四类显式平面、薄层、双来源和多锚点 | [`surface_pair`、`two_sources`](src/site_rules.rs) 选择布局。[`assembly_records`](src/legacy_assembly.rs) 保留作用位点、状态、区间、簇选项和初始拷贝。多锚点可从多个原体扩增。 | [平面状态与适配体](reports/9wu/archives.tsv)、[363215、363222、363789](reports/9ua/outcomes.tsv)、[371960、371998、372012、372019](reports/9abc/README.md)。无标记原档和带标记档有独立对照。 |
| 隔室通行、接触、增量和种群 | [`import`](src/legacy_assembly.rs) 与 [`transfer`](src/legacy_model.rs)。旧单对缺 TX1 时使用配对模型。多对方向和位点无法区分时需要 TX1。旧读取器的问题见 #25。 | [318572 等](reports/9hf/README.md)、[367957](reports/9xz/README.md)、[368231](reports/9yh/README.md)、[371998](reports/9abc/after.tsv)。不把单向证据算作旧读取器回读。 |
| 追加、复数变速及跨模式恢复 | [`read_staged`](src/legacy.rs)、[`Origin::read`](src/legacy_contact.rs) 按历史来源验证。物种和速率文件才推进阶段号。调度不会产生额外写入阶段。 | [317571](reports/9em/README.md)、[317575–317578](reports/9en/README.md)、[347423 等](reports/9mf/README.md)、[364476](reports/9vy/README.md)、[364524](reports/9vz/README.md)、[367505](reports/9xn/README.md)。 |

## 缺字段时的恢复选择

- RX1 记录活体身份、后续编号和需要保留的历史。RO1 保存独立抽样顺序，RA1 保存批次起点。旧文件可以证明映射时才用该映射。多个相同类型的未知幸存者和隐藏替换无法据现有数量恢复。保留有标记档和随机流，或 `-f "$input" -r "$native"`。
- PC1 标记接触写入者和旧反应来源，PS1 提供共享标签的分项计数。单一同源规则可从完整文本重建。多阶段使用原输入和所有追加文件。如旧档没有分项信息，按[独立观测说明](README.md#independent-free-counts-for-shared-point-observables)提供 `--cpp-free-counts FILE`。见 [349422 等](reports/9rb/README.md)、[351873 等](reports/9rx/README.md) 和 [371547](reports/9aaz/README.md)。
- BR1 指定刚体的写入规则及旧接触来源，SA1 指定新增膜杆的写入者和加入时钟。外部程序可能丢弃标记。保留原始文本及早期追加文件。可唯一对应已有阶段时用 `-f "$input" -a "$edit1" -a "$edit2" --import-cpp "$text" --cpp-rng "$rng" --cpp-stage 1` 等指定已执行的阶段。该选项不能创造已丢失的时钟。见 [317520、317521](reports/9ej/README.md) 和 [317571](reports/9em/README.md)。
- TX1 保存隔室物理参数和双向通行位点。未带标记的旧单对档使用 `-f "$input" --import-cpp "$text" --cpp-rng "$rng"`。使用匹配的模板，不从后续增量文件猜测缺失字段。
- C++ 的条件速率组在同一来源合并后只保留一个目标、标签和计数器。[解析器](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/classes/class_bngl_parser_functions.cpp) 不能保存 Rust 允许的同一来源不同目标的独立互斥动作。保留原生格式。多锚点 v23 未投影环边、曾退役的多锚点身份、缺计数的早期 v3 和缺载体方位的旧档也不得改写为包含虚构历史的串行记录。使用相应的[原生版本说明](CHECKPOINT_MATRIX.md)选择更早的完整断点。

## 关闭依据

O01c 为 B。质心加相对偏移后按原格式写绝对位置，读入再减质心。此操作与原生相对位点直接恢复的舍入路径不同。[371677 和 371714](reports/9aba/README.md) 保留约 5.6×10⁻¹⁷ nm 的原始差异，逐个分量按实际格式化操作精确复算，且后续物理输出、事件和随机状态一致。未调整误差阈值。原生回读仍要求字节一致。此结论限定在以上实际档案入口。P0–P11 的同版验收由 W15 独立记录。
