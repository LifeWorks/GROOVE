"""Build the migration review index from the reference tree and explicit assignments."""
import argparse
import csv
import re
import subprocess
from collections import Counter
from pathlib import Path

import priority_evidence
import round_priorities

RUST = Path(__file__).resolve().parents[1]
BASE = "8159fc9"
ROUND = "9gc"
LATEST = "9ta"
LABELS = {"ready": "✅ 指定范围通过", "verify": "🟢 待扩大验证", "partial": "🟡 部分支持",
          "missing": "🔴 未实现", "excluded": "⚪ 无需复制实现"}
ADDED = {"EXEs/serial_ids.hpp": "O01", "src/io/compartment_restart.hpp": "O01"}


def files(*args):
    return set(subprocess.check_output(["git", *args, "--", "EXEs", "include", "src"],
                                       cwd=RUST.parent, text=True).splitlines())


def references(text):
    def report(match):
        key = match.group(0)
        path = f"reports/{key}/README.md"
        return f"[{key}]({path})" if (RUST/path).is_file() else key

    return priority_evidence.link_issues(
        re.sub(r"(?<![a-zA-Z0-9/])9[a-z]{2}(?![a-zA-Z0-9/])", report, text))


def render():
    original = files("ls-tree", "-r", "--name-only", BASE)
    with (RUST/"reports/ea5cc6e5f4f2/cpp.tsv").open() as data:
        inventory = {r["reference_path"] for r in csv.DictReader(data, delimiter="\t")}
    if len(original) != 278 or original != inventory - {"src/io/compartment_restart.hpp"}:
        raise ValueError("reference tree differs from inventory")
    # The closing inventory belongs to the archived C++ tree, independently
    # of which Rust branch is checked out when regenerating this report.
    current = files("ls-tree", "-r", "--name-only", "0b2fe8e9f0bf6c094efadc820ae33c0540df8092")
    if current != original | ADDED.keys():
        raise ValueError(f"unclassified change: {current ^ (original | ADDED.keys())}")
    entries, owners = {}, {}
    for line in (RUST/"tools/features.txt").read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        key, status, name, modules, evidence, scope, todo, stems, history = line.split("|")
        if key in entries or status not in LABELS or not all((scope, todo, stems, history)):
            raise ValueError(line)
        paths = [] if modules == "-" else [f"src/{s}.rs" for s in modules.split()]
        if bool(paths) != (status not in ("missing", "excluded")):
            raise ValueError(f"missing implementation reference: {key}")
        for path in [*paths, evidence]:
            if not (RUST/path).is_file():
                raise ValueError(f"missing target: {path}")
        entries[key] = status, name, paths, evidence, scope, todo, history
        for stem in stems.split():
            if stem in owners:
                raise ValueError(f"duplicate assignment: {stem}")
            owners[stem] = key
    counts = Counter()
    used = set()
    rows = ["cpp\torigin\tgroup\tstatus\trust\tevidence"]
    for file in sorted(current):
        if file in ADDED:
            key = ADDED[file]
        else:
            stem = Path(file).stem
            if file.startswith("src/io_mpi/") and stem in ("write_pdb","write_all_species","print_complex_hist"):
                stem = "mpi_" + stem
            key = owners[stem]
            used.add(stem)
            counts[key] += 1
        status, _, paths, evidence, *_ = entries[key]
        rows.append("\t".join((file, BASE if file in original else "bridge", key, status,
                               ",".join(paths) or "-", evidence)))
    if used != owners.keys():
        raise ValueError(f"unused assignments: {owners.keys()-used}")
    if len(entries) != 36 or set(counts) != entries.keys():
        raise ValueError("expected 36 reference groups")
    priority_md, priority_tsv = priority_evidence.render(RUST, ROUND)
    latest = RUST / "reports" / LATEST
    assignments = round_priorities.render(latest)
    if assignments != (latest / "priorities.tsv").read_text():
        raise ValueError(f"stale P0–P11 evidence for {LATEST}")
    current = round_priorities.read(latest / "decisions.tsv")
    comparisons = round_priorities.read(latest / "comparison.tsv")
    stats = round_priorities.read(latest / "statistics.tsv")
    available = sum(row["observed"] != "-" for row in comparisons)
    changes = sum(row["changes"] != "-" for row in current)
    tested = sum(int(row["rows"]) for row in stats)
    passed = sum(int(row["pass"]) for row in stats)
    groups = Counter(v[0] for v in entries.values())
    delivery = (RUST / "tools/feature_matrix_delivery.txt").read_text().splitlines()
    md = ["# GROOVE 功能迁移矩阵", "", *delivery, "",
          f"维护后最近一轮同版回归 [{LATEST}](reports/{LATEST}/README.md) 覆盖 "
          f"[{len(current)} 项作业](reports/{LATEST}/decisions.tsv)和 "
          f"[{len(comparisons)} 张预期表](reports/{LATEST}/comparison.tsv)，"
          f"实际产出 {available} 张，"
          f"相对本轮方案有 {changes} 项判定变化。"
          f"[统计区间](reports/{LATEST}/statistics.tsv)通过 {passed}/{tested}。"
          f"[P0–P11 作业索引](reports/{LATEST}/priorities.tsv)列出每项的版本、队列和退出状态。"
          f"下方原始验收表保留 2026-12-22 的 {ROUND} 基线。", "",
          "下方功能组另列专项结果，版本见对应记录。基线 `8159fc9` 的 278 个文件各有一个主要审查入口，另列两份新增的 C++ 兼容头文件。"
          "同一文件可参与多个功能，文件归类仅用于定位。[逐文件清单](FEATURE_MATRIX.tsv)标明来源、Rust 入口和证据。", "",
          f"共 {len(entries)} 个功能组。" + "，".join(f"{label} {groups[k]} 组" for k,label in LABELS.items()) + "。"
          "各组工作量差异很大，不按行数或文件数计算完成百分比。", "",
          "✅ 适用于清单所述测试范围。🟢 表示已有实现和对照，需扩展边界。🟡 仍有已知限制。🔴 需要实现或明确兼容性方案。"
          "⚪ 仅排除特定实现细节。🐛 问题独立跟踪，修复后保留原始记录。缺失项的链接是审查背景。", "",
          *priority_md, "",
          "## 历史验收记录", "",
          "[9cv 同版复核](reports/9cv/README.md)覆盖 472 项常规测试、41 张表、两套离线包、输入清单、75 组 Rayon 对照、GUI 导出和 92 组 200 步续跑。另有 69 项物理测试，与常规测试有重合。下表保留每组的适用范围。", "",
          "1. R01 [多体竞争](reports/dbaf1815b0f3/README.md)保留 #80 的 15 个快速解离差异。[跨纤维再结合](reports/9bz/README.md)已通过 168 组对照。",
          "2. I05 [多次变速](TESTING.md#ordered-restart-changes)和[双位点追加](reports/9cd/README.md)。O01 分开验证原生、串行和进程消息。查阅[存档审查](ARCHIVE_AUDIT_2026-12-19.md)和[版本对照](CHECKPOINT_MATRIX.md)。",
          "3. P01、P03 已验证[分布式竞争选择](reports/9cd/README.md)，已复核[消息量](reports/9cg/README.md)和[P7 邻居交换](reports/9ch/README.md)，另见[分项计时](reports/9cv/EXCHANGE.md)及[P8–P11 同版对照](reports/9cv/README.md)。P02 已实现[离线接收合并](mpi/README.md#applying-a-sequence-of-sends)、[进程间迁移](reports/9bp/README.md)和[混合进程回传](reports/9co/README.md)。",
          "4. 参见[独立状态标签](reports/9cq/README.md)、[种群串行交换](reports/9cp/README.md)、[双位点种群更新](reports/9cn/README.md)、[交替变速](reports/9cm/README.md)、[同版回归和显式膜重试](reports/9ce/README.md)、[多伙伴竞争](reports/9ca/README.md)及[隔室对照](reports/9cc/README.md)。保留 #87 的三例差异。", "",
          "## 按功能审查", "",
          "各行的范围链接到主要对照。专项可能早于或晚于上方同版回归。历史证据不替代当前版本的判定。", "",
          "| 编号 | 范围 | 状态 | 基线文件数 | Rust 入口 | 已核对范围 | 保留差异或下一项 |",
          "|---|---|---|---:|---|---|---|"]
    for key, (status, name, paths, evidence, scope, todo, history) in entries.items():
        links = "、".join(f"[{p[4:-3]}]({p})" for p in paths) or "—"
        md.append(f"| {key} | [{name}]({evidence}) | {LABELS[status]} | {counts[key]} | {links} | "
                  f"{references(scope)} | {references(todo)} |")
    md.extend(["", "## 分组历史对照", ""])
    for key, (_, name, *_, history) in entries.items():
        if history != "-":
            md.extend([f"**{key} {name}**", "", references(history).rstrip("。")+"。", ""])
    md.pop()
    md.extend(["", "## 维护方式", "",
               "从仓库根目录执行 `python3 -B rust/tools/feature_matrix.py --check` 核验。修改[功能定义](tools/features.txt)或[阶段定义](tools/priorities.txt)后去掉 `--check` 重建。"
               "程序核对文件归类、作业终态、求解器版本、补充作业依赖和统计方案。状态和验收范围由人工依据测试更新。"])
    for link in re.findall(r"\]\(([^)#]+)", "\n".join(md)):
        if not link.startswith("https://") and link not in ("FEATURE_MATRIX.tsv", "PRIORITIES.tsv"):
            if not (RUST/link).is_file():
                raise ValueError(f"missing link {link}")
    return {"PRIORITIES.tsv": priority_tsv, "FEATURE_MATRIX.tsv": "\n".join(rows)+"\n", "FEATURE_MATRIX.md": "\n".join(md)+"\n"}


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    for name, data in render().items():
        target = RUST/name
        if args.check:
            if target.read_text() != data:
                raise SystemExit(f"stale matrix: {name}")
        else:
            target.write_text(data)
    print(f"278 reference files, 2 bridge headers and P0–P11 on {ROUND} and {LATEST} accounted for")
