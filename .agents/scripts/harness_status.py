#!/usr/bin/env python3
"""Decide whether the self-check loop has actually run for what changed.

Generic status engine. It reads a harness policy (`.config/harness.json` by
default), works out which files changed (this session, the staged set at
commit, or the whole working tree), maps each to the gates the policy
requires, and checks the gate ledger for a validator-written PASS that is fresh
enough: newer than the change, or carrying the file's current hash. It exits
nonzero and names the exact command still owed.

Callers:
- a Claude Code Stop hook runs `--mode stop` and blocks the stop while gates
  are unsatisfied;
- a git pre-commit hook runs `--mode commit` against the staged files;
- a human runs `--mode report`.

Escape hatch: a declared blocker (`--declare-blocker GATE --reason ...`)
satisfies the requirement while being reported loudly. It is honest; it is not
a PASS.

Usage:
    harness_status.py --archive-root . --mode stop --session-start YYYYMMDDHHmmss [--json]
    harness_status.py --archive-root . --mode commit
    harness_status.py --archive-root . --mode report
    harness_status.py --archive-root . --declare-blocker GATE --reason "..."
    harness_status.py --archive-root . --config path/to/harness.json ...
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from datetime import datetime, timedelta
from pathlib import Path

STAMP = "%Y%m%d%H%M%S"
CONFIG_CANDIDATES = (".config/harness.json", ".agents/harness.json", "harness.json")


def load_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def saturday_of(day: datetime) -> str:
    return (day + timedelta(days=(5 - day.weekday()) % 7)).strftime("%Y%m%d")


def glob_to_regex(pattern: str) -> re.Pattern[str]:
    out = ""
    i = 0
    while i < len(pattern):
        if pattern.startswith("**/", i):
            out += "(?:.*/)?"
            i += 3
            continue
        if pattern.startswith("**", i):
            out += ".*"
            i += 2
            continue
        char = pattern[i]
        out += "[^/]*" if char == "*" else "[^/]" if char == "?" else re.escape(char)
        i += 1
    return re.compile("^" + out + "$", re.IGNORECASE)


class Harness:
    def __init__(self, root: Path, config_path: Path | None = None) -> None:
        self.root = root.resolve()
        if config_path is None:
            for candidate in CONFIG_CANDIDATES:
                if (self.root / candidate).is_file():
                    config_path = self.root / candidate
                    break
        if config_path is None or not config_path.is_file():
            raise SystemExit("BLOCKED: no harness policy found; expected one of " + ", ".join(CONFIG_CANDIDATES))
        self.config = load_json(config_path)
        module_path = Path(self.config["ledger_module"])
        if not module_path.is_absolute():
            module_path = self.root / module_path
        sys.path.insert(0, str(module_path.parent))
        import gate_ledger  # type: ignore
        self.ledger = gate_ledger
        self.today = datetime.now()

    def ledger_path(self, week: str | None = None) -> Path:
        week = week or saturday_of(self.today)
        value = self.config["ledger"].replace("{week}", week).replace("{month}", self.today.strftime("%Y%m"))
        return self.root / value

    def session_state_dir(self) -> Path:
        value = self.config["session_state_dir"]
        for key in ("temp_root", "state_root"):
            if key in self.config:
                value = value.replace("{" + key + "}", str(self.config[key]))
        path = Path(value)
        return path if path.is_absolute() else (self.root / path).resolve()

    def entries(self) -> list[dict]:
        found: list[dict] = []
        seen: set[Path] = set()
        for offset in (7, 0):
            path = self.ledger_path(saturday_of(self.today - timedelta(days=offset)))
            if path in seen or not path.is_file():
                continue
            seen.add(path)
            found.extend(self.ledger.load_entries(path))
        found.sort(key=lambda entry: str(entry.get("ts", "")))
        return found

    def git(self, *args: str) -> list[str]:
        completed = subprocess.run(["git", *args], cwd=self.root, text=True, capture_output=True,
                                   encoding="utf-8", errors="replace", check=False)
        if completed.returncode != 0:
            return []
        return [line for line in completed.stdout.splitlines() if line.strip()]

    def changed_files(self, mode: str, since: datetime | None) -> list[tuple[str, datetime]]:
        if mode == "commit":
            names = self.git("diff", "--cached", "--name-only", "--diff-filter=ACMR")
        else:
            names = []
            for line in self.git("status", "--porcelain", "--untracked-files=all"):
                path = line[3:]
                if " -> " in path:
                    path = path.split(" -> ", 1)[1]
                names.append(path.strip().strip('"'))
        result: list[tuple[str, datetime]] = []
        for name in names:
            relative = name.replace("\\", "/")
            path = self.root / relative
            if not path.is_file():
                continue
            modified = datetime.fromtimestamp(path.stat().st_mtime)
            if since is not None and modified < since:
                continue
            result.append((relative, modified))
        return result

    def week_of_file(self, relative: str) -> str:
        head = relative.split("/", 1)[0]
        return head if re.fullmatch(r"\d{8}", head) else saturday_of(self.today)

    def expand(self, text: str, relative: str) -> str:
        return (text.replace("{file}", relative)
                    .replace("{week_of_file}", self.week_of_file(relative))
                    .replace("{week}", saturday_of(self.today))
                    .replace("{ledger}", self.ledger_path().relative_to(self.root).as_posix()))

    def ledger_satisfied(self, spec: dict, relative: str, modified: datetime, entries: list[dict]) -> tuple[str, str]:
        gate = spec["gate"]
        script = spec.get("script")
        scripts_any = spec.get("script_any")
        args = [self.expand(text, relative) for text in
                list(spec.get("args", [])) + list(spec.get("command_contains", []))]
        fresh = spec.get("fresh", "after_change")
        stamp = modified.strftime(STAMP)
        inputs = [self.root / relative] if fresh == "hash" else None
        since = stamp if fresh == "after_change" else None
        reasons: list[str] = []
        for candidate in ([script] if script else (scripts_any or [None])):
            entry, why = self.ledger.latest_pass(entries, gate, inputs, candidate, args, since, self.root)
            if entry:
                return "PASS", f"{entry['id']} at {entry['ts']}"
            reasons.extend(why[:2])
        blocker = self.ledger.latest_blocker(entries, gate, stamp)
        if blocker:
            return "BLOCKED", f"declared {blocker['id']}: {blocker.get('reason')}"
        return "MISSING", "; ".join(dict.fromkeys(reasons)) or "no entry"

    def file_touched(self, spec: dict, relative: str, modified: datetime) -> tuple[str, str]:
        reasons: list[str] = []
        for template in spec.get("path_any") or [spec["path"]]:
            target = self.root / self.expand(template, relative)
            shown = target.relative_to(self.root).as_posix()
            if not target.is_file():
                reasons.append(f"{shown} does not exist")
                continue
            if datetime.fromtimestamp(target.stat().st_mtime) < modified - timedelta(seconds=2):
                reasons.append(f"{shown} is older than {relative}")
                continue
            if spec.get("must_contain_today"):
                text = target.read_text(encoding="utf-8", errors="replace")
                iso = self.today.strftime("%Y-%m-%d")
                if iso not in text and self.today.strftime("%Y%m%d") not in text:
                    reasons.append(f"{shown} has no entry dated {iso}")
                    continue
            return "PASS", f"{shown} updated after the change"
        return "MISSING", "; ".join(reasons)

    def evaluate_requirement(self, spec: dict, relative: str, modified: datetime, entries: list[dict]) -> tuple[str, str]:
        if spec.get("kind") == "file_touched":
            return self.file_touched(spec, relative, modified)
        state, detail = self.ledger_satisfied(spec, relative, modified, entries)
        if state == "PASS":
            return state, detail
        for alternative in spec.get("any_of", []):
            results = [self.ledger_satisfied(item, relative, modified, entries) for item in alternative]
            if all(result[0] == "PASS" for result in results):
                return "PASS", "alternative: " + ", ".join(f"{item['gate']} {r[1]}" for item, r in zip(alternative, results))
            if all(r[0] in {"PASS", "BLOCKED"} for r in results) and any(r[0] == "BLOCKED" for r in results):
                return "BLOCKED", "alternative: " + "; ".join(r[1] for r in results if r[0] == "BLOCKED")
        return state, detail

    def evaluate(self, mode: str, since: datetime | None) -> dict:
        entries = self.entries()
        changed = self.changed_files(mode, since)
        compiled = [(trigger, [glob_to_regex(p) for p in trigger["match"]]) for trigger in self.config["triggers"]]
        findings: list[dict] = []
        for relative, modified in changed:
            for trigger, patterns in compiled:
                if not any(pattern.match(relative) for pattern in patterns):
                    continue
                for spec in trigger["requires"]:
                    state, detail = self.evaluate_requirement(spec, relative, modified, entries)
                    findings.append({"file": relative, "changed": modified.strftime(STAMP), "trigger": trigger["name"],
                                     "gate": spec["gate"], "state": state, "detail": detail,
                                     "hint": self.expand(spec.get("hint", ""), relative)})
        unsatisfied = [item for item in findings if item["state"] == "MISSING"]
        blocked = [item for item in findings if item["state"] == "BLOCKED"]
        return {"mode": mode, "since": since.strftime(STAMP) if since else None,
                "changed_files": [relative for relative, _ in changed],
                "ledger": self.ledger_path().relative_to(self.root).as_posix(),
                "findings": findings, "unsatisfied": unsatisfied, "declared_blockers": blocked,
                "ok": not unsatisfied}


def render(result: dict) -> str:
    lines = [f"HARNESS {'PASS' if result['ok'] else 'FAIL'}: mode={result['mode']} "
             f"changed={len(result['changed_files'])} unsatisfied={len(result['unsatisfied'])} "
             f"declared_blockers={len(result['declared_blockers'])} ledger={result['ledger']}"]
    if result["since"]:
        lines.append(f"files considered: modified since {result['since']}")
    seen: set[tuple[str, str]] = set()
    for item in result["unsatisfied"]:
        lines.append(f"  MISSING {item['gate']:28} {item['file']}")
        lines.append(f"          {item['detail']}")
        key = (item["gate"], item["hint"])
        if key not in seen and item["hint"]:
            lines.append(f"          run: {item['hint']}")
            seen.add(key)
    for item in result["declared_blockers"]:
        lines.append(f"  BLOCKED {item['gate']:28} {item['file']}  {item['detail']}")
    passed = [item for item in result["findings"] if item["state"] == "PASS"]
    if passed:
        lines.append(f"  satisfied: {len(passed)} requirement(s)")
    if not result["findings"] and result["changed_files"]:
        lines.append("  no gated files among the changes")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--archive-root", type=Path, required=True)
    parser.add_argument("--config", type=Path, help="harness policy; default: the first of " + ", ".join(CONFIG_CANDIDATES))
    parser.add_argument("--mode", choices=("stop", "commit", "report"), default="report")
    parser.add_argument("--session-start", help="YYYYMMDDHHmmss; only files modified after this count")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--declare-blocker", metavar="GATE")
    parser.add_argument("--reason")
    args = parser.parse_args()

    harness = Harness(args.archive_root, args.config)
    if args.declare_blocker:
        if not args.reason or len(args.reason.strip()) < 20:
            raise SystemExit("BLOCKED: --reason of at least 20 characters is required")
        entry = harness.ledger.append_entry(harness.ledger_path(), {
            "gate": args.declare_blocker, "status": "BLOCKED", "exit_code": None, "command": [],
            "cwd": harness.ledger.normalize(harness.root), "inputs": [], "stdout_tail": "", "stderr_tail": "",
            "duration_s": None, "reason": args.reason.strip()})
        print(f"LEDGER BLOCKED: gate={args.declare_blocker} id={entry['id']} -> {harness.ledger_path()}")
        return 0

    since = None
    if args.session_start:
        since = datetime.strptime(args.session_start, STAMP)
    elif args.mode == "stop":
        since = datetime.now() - timedelta(hours=int(harness.config.get("fallback_window_hours", 6)))
    result = harness.evaluate(args.mode, since)
    print(json.dumps(result, indent=1) if args.json else render(result))
    return 0 if result["ok"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
