"""Join the approved priority scopes to receipts from one pinned round."""
from collections import Counter
import csv
from hashlib import sha256
from io import StringIO
from pathlib import Path
import re


def read(file):
    with file.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def digest(file):
    return sha256(file.read_bytes()).hexdigest()


def require(ok, why):
    if not ok:
        raise ValueError(why)


def link_issues(text):
    return re.sub(r"#(\d+)", r"[#\1](https://github.com/LifeWorks/GROOVE/issues/\1)", text)


def confirm_round_tables(stage):
    # Check the source of each decision here. Full ZIP replay belongs on PBS.
    expected = {}
    for line in (stage/"evidence.sha256").read_text().splitlines():
        value, name = line.split("  ", 1)
        require(name not in expected, f"duplicate evidence {name}")
        expected[name] = value
    for name in ("queue.tsv", "receipts.tsv", "outcomes.tsv", "statistics.tsv", "tables.tsv"):
        require(expected.get(name) == digest(stage/name), f"stale round data {name}")
    return expected


def confirm_small_archive(folder):
    manifest = (folder/"evidence.sha256").read_text()
    hashes = "".join(digest(p)+"  "+p.name+"\n" for p in sorted(folder.iterdir())
                     if p.name!="evidence.sha256")
    require(manifest == hashes, f"evidence changed in {folder}")


def sources(stage, jobs, checks, expected):
    """Validate original producers before attaching raw and renamed tables to a job."""
    outputs = {row["test"]: {} for row in checks}
    for row in read(stage/"tables.tsv"):
        test, source = row["test"], row["file"]
        require(test in outputs and jobs[test][1]["job"] == row["job"],
                f"wrong producing job for {test}/{source}")
        require(source not in outputs[test], f"duplicate result {test}/{source}")
        outputs[test][source] = row
    for row in checks:
        require(len(outputs[row["test"]]) == int(row["tables"]), f"table count for {row['test']}")

    # Several drivers call their file results.tsv. Compare the original name,
    # job and bytes, including the separately produced history files (#244).
    pairs = [(test, "results.tsv", test+".tsv")
             for test in ("suite", "secondary", "rayon", "continuation", "downstream")]
    pairs += [("history_compare_join", f, f)
              for f in ("psf.tsv", "segments.tsv", "pivots.tsv", "weights.tsv")]
    pairs += [("shards", f, f) for f in ("exchange.tsv", "traffic.tsv", "collectives.tsv")]
    pairs += [("neighbors", "idle.tsv", "idle.tsv"), ("domain_scale", "timings.tsv", "timings.tsv")]
    pairs += [(test, "intervals.tsv", test+".tsv")
              for test in ("domain_physics", "domain_planes", "domain_lateral")]
    for test, source, saved in pairs:
        require(outputs[test][source]["sha256"] == expected[saved] == digest(stage/saved),
                f"wrong source for {saved}")
    require(set(outputs["consumers"]) == {"comparison.tsv", "rotation.tsv", "gui.tsv"},
            "consumer outputs changed")
    return outputs


def register(stage, subdir, jobs):
    folder = stage/subdir
    if subdir:
        confirm_small_archive(folder)
    runs = read(folder/"queue.tsv")
    receipts = read(folder/"receipts.tsv")
    require(len(runs) == len(receipts) > 0, f"missing receipts in {folder}")
    for job, row in zip(runs, receipts):
        test = job["test"]
        require(test not in jobs, f"duplicate job name {test}")
        require(all(job[k] == row[k] for k in ("test","job","queue")), f"wrong receipt for {test}")
        require(row["state"] == "F" and row["ended"] != "-", f"pending {test}")
        fields = job["variables"].split(",")
        args = dict(arg.split("=",1) for arg in fields)
        require(len(fields) == len(args), f"duplicate PBS argument in {test}")
        for k in ("REVISION", "DRIVER"):
            if k in args:
                require(re.fullmatch("[0-9a-f]{40}", args[k]), f"invalid {k} for {test}")
        jobs[test] = (subdir,job,row,args)


def verify_ensembles(stage, jobs):
    decisions = read(stage/"statistics.tsv")
    intervals = [row for row in read(stage/"tables.tsv") if row["file"]=="intervals.tsv"]
    outcomes = {row["test"]:row for row in decisions}
    stored = {row["test"]:row for row in intervals}
    counts = read(stage/"review/ensembles.tsv")
    require(len(decisions)==len(intervals)==len(counts)==len(outcomes)==9
            and {r["test"] for r in counts} == outcomes.keys() == stored.keys(),
            "incomplete ensemble review")
    for row in counts:
        test, protocol = row["test"],row["protocol"]
        require(row["job"] == jobs[test][1]["job"] == stored[test]["job"], test)
        require(row["intervals_sha256"] == stored[test]["sha256"], test)
        require(all(row[k] == outcomes[test][k] for k in ("job","pass","fail")), test)
        for key, name in [("protocol","protocol.md"),
                          ("checker","check.py" if protocol=="9cl" else "compare.py")]:
            require(row[key+"_sha256"] == digest(stage.parent/protocol/name),
                    f"review {protocol}/{name} against the tested revision")
    fail = [(r["test"],r["pass"],r["fail"]) for r in counts if r["fail"]!="0"]
    require(fail==[("domain_planes","27","1")] and sum(int(r["pass"]) for r in counts)==185,
            "update the documented interval decisions")
    require(sum(int(r["tables"])*int(r["rows_per_table"]) for r in counts)==233472,
            "incorrect layout row count")


def final_report(stage, jobs):
    """Check the counts quoted in the 9gc handoff against the two saved reviews."""
    selected = {job["job"]: receipt for sub, job, receipt, _ in jobs.values() if sub != "review"}
    require(len(selected) == 272, "incomplete candidate")
    attempts = set()
    repeats = set()
    for folder, expected in (("attempts", 41), ("absent", 1)):
        original = {r["job"]: r for r in read(stage/folder/"receipts.tsv")}
        links = read(stage/folder/"replacements.tsv")
        require(len(original) == len(links) == expected, f"missing {folder} records")
        for pair in links:
            old, new = pair["from_job"], pair["to_job"]
            require(old in original and old not in attempts and old not in selected
                    and new in selected and new not in repeats, "invalid replacement pair")
            require(original[old]["test"] == pair["test"] == selected[new]["test"]
                    and selected[new]["exit"] == "0", "wrong replacement result")
            attempts.add(old)
            repeats.add(new)
    changes = read(stage/"offset/changes.tsv")
    require(Counter(row["test"] for row in changes) ==
            {"competition": 1, "concurrent": 2, "crossing": 5}, "wrong release review")
    strict = (stage/"offset/strict.txt").read_text()
    for name in ("capture", "verify"):
        log = (stage/"review"/(name+".log.txt")).read_text()
        require(strict.endswith("exit=1\n") and strict in log and
                "367 byte matches, 6 normalized matches and 3 changed tables" in log and
                "all 80 rows on each side, with 8 coordinate corrections" in log,
                f"missing strict comparison in {name}")


def render(rust, name):
    stage = rust/"reports"/name
    expected = confirm_round_tables(stage)
    jobs = {}
    for subdir in ("", "threads", "chains", "hybrid", "review"):
        register(stage, subdir, jobs)
    require(len({j["job"] for _,j,_,_ in jobs.values()})==len(jobs), "duplicate job number")
    revisions = {args["REVISION"] for sub,_,_,args in jobs.values() if sub=="" and "REVISION" in args}
    require(len(revisions) == 1, "expected one solver revision")
    rev, = revisions
    for test, (sub,j,r,args) in jobs.items():
        if sub == "review":
            require(args["STAGE"] == name, f"wrong round for {test}")
        else:
            if "REVISION" in args:
                require(args["REVISION"] == rev, f"different solver in {test}")
            else:
                source, parameter = {"continuation":("package","SERIAL_PACKAGE"),
                                     "downstream":("continuation","LONG_JOB")}[test]
                require(args[parameter]==jobs[source][1]["job"]+".bcm11", test)
        if sub:
            require(r["exit"]=="0", f"review {test} before promotion")
    for test, parent, parameter in (
        ("threads","thread_build","BUILD_JOB"), ("threads","rayon","RAYON_JOB"),
        ("thread_results","threads","THREAD_JOB"), ("thread_chain","threads","THREAD_JOB"),
        ("thread_chain","rayon","RAYON_JOB"), ("hybrid_scale","hybrid","HYBRID_JOB"),
        ("hybrid_nodes","hybrid","HYBRID_JOB"),
    ):
        require(jobs[test][3][parameter] == jobs[parent][1]["job"]+".bcm11",
                f"wrong parent for {test} in {parameter}")
    for label in ("capture","verify"):
        log = (stage/f"review/{label}.log.txt").read_text().splitlines()
        require(log[0]=="Review "+jobs[label][3]["REVISION"] and log[1]=="Stage "+name and log[-1]=="exit=0"
                and f"Rechecking {name} {rev}" in log, f"wrong review build for {label}")
    confirm_small_archive(stage/"machines")
    verify_ensembles(stage,jobs)
    checks = read(stage/"outcomes.tsv")
    main = {test for test, (sub,*_) in jobs.items() if not sub}
    require(len(checks) == len(main) and {r["test"] for r in checks} == main, "outcome coverage")
    for row in checks:
        receipt = jobs[row["test"]][2]
        require(receipt["job"] == row["job"] and receipt["exit"] == row["scheduler"], row["job"])
    outputs = sources(stage, jobs, checks, expected)
    producer = {test: job["job"] for test, (_,job,_,_) in jobs.items()}
    failed = Counter(r["scheduler"] for r in checks)
    parts = [f"{count} 个退出 {code}" for code,count in sorted(failed.items())]
    urls = f"reports/{name}"
    md = [
        "## P0–P11 验收", "",
        f"共同求解器 [`{rev}`]({urls}/README.md)，"
        f"[{len(checks)} 个主作业]({urls}/queue.tsv)中，{'，'.join(parts)}。"
        f"另有 [3 个线程作业]({urls}/threads/queue.tsv)、[1 个连续重启作业]({urls}/chains/queue.tsv)、"
        f"[3 个混合作业]({urls}/hybrid/queue.tsv)和 [2 个归档复核作业]({urls}/review/queue.tsv)。",
        "",
        "P0–P11 是验收阶段。下方 P01、P02、P03 是源文件分组。"
        "同一个作业可以支撑多项验收。查阅[阶段与作业对应表](PRIORITIES.tsv)可找到提交、驱动、队列、退出码和原始表名。",
        "",
        f"P0 的 {producer['consumers']} 核对 GUI、格式和旋转。"
        f"{producer['downstream']} 读取 [92 条输出]({urls}/downstream.tsv)。"
        f"{producer['history_compare_join']} 核对 [368 个分段]({urls}/segments.tsv)、"
        f"[PSF]({urls}/psf.tsv) 和 [10 个历史断点]({urls}/pivots.tsv)。",
        "",
        "P7–P11 对应 [#101](https://github.com/LifeWorks/GROOVE/issues/101)。"
        "2026-12-22 核对时五项均未勾选。此后已按[同版证据](reports/9aca/README.md)逐项完成，"
        "并于 2026-12-27 在 GitHub [确认关闭](reports/9abu/close-101.json)。"
        "表中结论限定于所列模型，保留所有原版差异。"
        f"详见[独立重放]({urls}/README.md)和[恢复记录](MAINTENANCE_RECOVERY.md)。",
        "",
        "| 阶段 | 判定 | 已验证内容 | 适用范围与缺口 |",
        "|---|---|---|---|",
    ]
    if name == "9gc":
        final_report(stage, jobs)
        md[4:4] = [
            f"冻结版本累计提交 314 次。保留 [41 次中断]({urls}/attempts/README.md)"
            f"和 [1 次输出缺失]({urls}/absent/README.md)，完成 272 项比较。"
            f"376 张表中 367 张逐字节匹配，6 张按预定规则匹配。"
            f"[严格比较]({urls}/offset/strict.txt)仍退出 1，"
            f"另 3 张表的 [8 行变化]({urls}/offset/README.md)由 "
            "[#237](https://github.com/LifeWorks/GROOVE/issues/237) 修正前后对照复现。",
            "",
        ]
    table = StringIO()
    out = csv.writer(table,delimiter="\t",lineterminator="\n")
    out.writerow("priority scope test job queue exit solver driver manifest evidence raw_tables".split())
    order = []
    for line in (rust/"tools/priorities.txt").read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        key,title,verdict,selected,evidence,scope,limit = line.split("|")
        order.append(key)
        require((stage/evidence).is_file(), f"missing evidence {key}")
        if "/" not in evidence:
            require(expected.get(evidence) == digest(stage/evidence), f"stale evidence {key}")
        cases = selected.split()
        require(len(cases)==len(set(cases))>0 and scope and limit, key)
        for test in cases:
            subdir, job, receipt, args = jobs[test]
            require(receipt["exit"] == ("1" if test=="domain_planes" else "0"),
                    f"review verdict for {key}: {test}")
            driver = args.get("DRIVER",rev) if subdir!="review" else args["REVISION"]
            out.writerow([key,title,test,job["job"],job["queue"],receipt["exit"],rev,driver,
                          (stage/subdir/"queue.tsv").relative_to(rust),f"{urls}/{evidence}",
                          ",".join(sorted(outputs.get(test, {}))) or "-"])
        md.append(f"| [{key} {title}]({urls}/{evidence}) | {verdict} | "
                  f"{link_issues(scope)} | {link_issues(limit)} |")
    require(order == [f"P{i}" for i in range(12)], "expected P0 through P11 in order")
    return md,table.getvalue()
