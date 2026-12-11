#!/usr/bin/env python3
"""只读检查仓库结构与工程规范符合情况。

识别标志文件，判断仓库形态，检查 workspace 声明与成员是否一致、锁文件位置、
关键文档与常见问题，输出 error / warning / info。

本脚本不移动、删除、重命名文件，不修改任何 manifest 或锁文件。

用法：
    python3 repo_check.py <仓库根> [--format text|json] [--fail-on error|warning|info]
                          [--exclude PATTERN ...]

退出码：0 通过；1 达到 --fail-on 级别（默认不因发现而失败）；2 参数或运行错误。
"""

from __future__ import annotations

import argparse
import json
import sys
from dataclasses import asdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from _checks import Checker, sort_findings, summarize  # noqa: E402
from _scan import LEVEL_RANK, Scan, classify  # noqa: E402

VERSION = "0.1.0"


def build_report(root: str, excludes: list[str]) -> dict:
    scan = Scan(root, excludes)
    shape, reasons = classify(scan)
    findings = sort_findings(Checker(scan, shape).run())
    return {
        "root": str(scan.root),
        "shape": shape,
        "shape_reasons": reasons,
        "projects": [p.to_dict() for p in scan.project_list()],
        "workspaces": [w.to_dict() for w in scan.workspaces],
        "findings": [asdict(f) for f in findings],
        "summary": summarize(findings),
    }


def render_text(report: dict) -> str:
    lines = [f"root: {report['root']}", f"shape: {report['shape']}"]
    lines.extend(f"  - {r}" for r in report["shape_reasons"])
    lines.append("")
    lines.append("projects:")
    if report["projects"]:
        for p in report["projects"]:
            ws = f"  (workspace: {p['workspace']})" if p["workspace"] else ""
            name = f" {p['name']}" if p["name"] else ""
            lines.append(f"  {p['path']:<24} {p['ecosystem']:<8}{name}{ws}")
    else:
        lines.append("  (none)")
    if report["workspaces"]:
        lines.append("")
        lines.append("workspaces:")
        for w in report["workspaces"]:
            lines.append(
                f"  {w['tool']:<8} {w['root']:<16} members {len(w['members'])}, "
                f"missing {len(w['missing'])}, undeclared {len(w['undeclared'])}"
            )
    lines.append("")
    lines.append("findings:")
    if report["findings"]:
        for f in report["findings"]:
            rule = f"  [{f['rule']}]" if f["rule"] else ""
            lines.append(f"  {f['level']:<8} {f['code']:<38} {f['path']}{rule}")
            lines.append(f"           {f['message']}")
    else:
        lines.append("  (none)")
    s = report["summary"]
    lines.append("")
    lines.append(f"summary: error {s['error']}, warning {s['warning']}, info {s['info']}")
    return "\n".join(lines) + "\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="只读检查仓库结构与工程规范符合情况。")
    parser.add_argument("root", nargs="?", default=".", help="仓库根目录（默认当前目录）")
    parser.add_argument("--format", choices=("text", "json"), default="text")
    parser.add_argument("--fail-on", choices=("error", "warning", "info"), default=None)
    parser.add_argument("--exclude", action="append", default=[], metavar="PATTERN", help="额外排除的目录 glob，可重复")
    parser.add_argument("--version", action="version", version=f"repo_check {VERSION}")
    args = parser.parse_args(argv)

    root = Path(args.root)
    if not root.is_dir():
        print(f"repo_check: 不是目录：{args.root}", file=sys.stderr)
        return 2
    try:
        report = build_report(args.root, args.exclude)
    except OSError as exc:
        print(f"repo_check: 扫描失败：{exc}", file=sys.stderr)
        return 2

    if args.format == "json":
        print(json.dumps(report, ensure_ascii=False, indent=2))
    else:
        print(render_text(report), end="")

    if args.fail_on is not None:
        threshold = LEVEL_RANK[args.fail_on]
        if any(LEVEL_RANK[f["level"]] <= threshold for f in report["findings"]):
            return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
