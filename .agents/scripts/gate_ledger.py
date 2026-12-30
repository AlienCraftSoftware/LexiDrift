#!/usr/bin/env python3
"""Append-only gate ledger: evidence that a check ran, written by the check.

The problem this solves
-----------------------
A run record whose stage flags are written by the agent is attestation: a PASS
means the stage was *claimed*, not that any output was inspected. The ledger
turns that around. A validator is executed through this runner (or records its
own result through the library), and the runner writes what actually happened:
the exact command, its exit code, the SHA-256 of every input file it was given,
and the time. A gate that consults the ledger is verifying a fact about a
process that ran, not a belief the agent typed.

What the ledger is not
----------------------
It is not tamper-proof. An agent determined to deceive can append a line by
hand. It is designed against the failure that actually recurs, which is a
check that is forgotten, skipped, or claimed on the strength of a successful
save. The `verify` subcommand compares input hashes against the files as they
are now, so a PASS recorded before the artifact was edited again does not
count, and the command line is stored so a verifier can insist on the real
script rather than `python -c "exit(0)"`.

Portability
-----------
This module stores paths, hashes, exit codes and output tails. It stores no
personal data of its own and no host vocabulary. The host decides where the
ledger file lives; nothing here chooses a location.

Usage
-----
    gate_ledger.py run     --ledger L --gate NAME [--input PATH ...] -- CMD ARGS...
    gate_ledger.py verify  --ledger L --gate NAME [--input PATH ...]
                           [--script BASENAME] [--arg TEXT ...] [--since YYYYMMDDHHmmss]
    gate_ledger.py declare --ledger L --gate NAME --status BLOCKED --reason TEXT
    gate_ledger.py list    --ledger L [--gate NAME] [--limit N]

Entry shape (one JSON object per line):

    {"id": "20261007153012-3f9a", "ts": "20261007153012", "gate": "docx_valid",
     "status": "PASS", "exit_code": 0, "command": ["python", "check_docx_valid.py", "x.docx"],
     "cwd": "...", "inputs": [{"path": "...", "sha256": "..."}],
     "stdout_tail": "...", "stderr_tail": "...", "duration_s": 1.2, "reason": null}

`ts` is a local DATETIME STAMP, YYYYMMDDHHmmss, digits only.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import secrets
import subprocess
import sys
import time
from datetime import datetime
from pathlib import Path

STAMP = "%Y%m%d%H%M%S"
TAIL = 2000


def now_stamp() -> str:
    return datetime.now().strftime(STAMP)


def file_digest(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def normalize(path: Path | str, base: Path | None = None) -> str:
    candidate = Path(path)
    if not candidate.is_absolute() and base is not None:
        candidate = base / candidate
    try:
        resolved = candidate.resolve()
    except OSError:
        resolved = candidate.absolute()
    return resolved.as_posix().lower() if os.name == "nt" else resolved.as_posix()


def input_record(path: Path | str, base: Path | None = None) -> dict:
    candidate = Path(path)
    if not candidate.is_absolute() and base is not None:
        candidate = base / candidate
    return {"path": normalize(candidate), "sha256": file_digest(candidate)}


def detect_inputs(command: list[str], cwd: Path) -> list[Path]:
    """Every argument that is an existing regular file is an input worth hashing."""
    found: list[Path] = []
    for argument in command[1:]:
        if "=" in argument and not Path(argument).exists():
            argument = argument.split("=", 1)[1]
        candidate = Path(argument)
        if not candidate.is_absolute():
            candidate = cwd / candidate
        if candidate.is_file():
            found.append(candidate)
    return found


def load_entries(ledger: Path) -> list[dict]:
    if not ledger.is_file():
        return []
    entries: list[dict] = []
    for line_number, line in enumerate(ledger.read_text(encoding="utf-8").splitlines(), 1):
        line = line.strip()
        if not line:
            continue
        try:
            entries.append(json.loads(line))
        except json.JSONDecodeError as exc:
            raise SystemExit(f"BLOCKED: ledger line {line_number} is not JSON: {ledger}: {exc}")
    return entries


def append_entry(ledger: Path, entry: dict) -> dict:
    entry = dict(entry)
    entry.setdefault("ts", now_stamp())
    entry.setdefault("id", f"{entry['ts']}-{secrets.token_hex(2)}")
    ledger.parent.mkdir(parents=True, exist_ok=True)
    with ledger.open("a", encoding="utf-8", newline="\n") as handle:
        handle.write(json.dumps(entry, ensure_ascii=True) + "\n")
    return entry


def record_result(ledger: Path, gate: str, command: list[str], exit_code: int, inputs: list[Path | str],
                  cwd: Path | None = None, stdout: str = "", stderr: str = "", duration_s: float | None = None,
                  reason: str | None = None) -> dict:
    """Library entry point for a script that records its own result."""
    cwd = cwd or Path.cwd()
    entry = {
        "gate": gate,
        "status": "PASS" if exit_code == 0 else "FAIL",
        "exit_code": exit_code,
        "command": [str(part) for part in command],
        "cwd": normalize(cwd),
        "inputs": [input_record(path, cwd) for path in inputs],
        "stdout_tail": stdout[-TAIL:],
        "stderr_tail": stderr[-TAIL:],
        "duration_s": round(duration_s, 3) if duration_s is not None else None,
        "reason": reason,
    }
    return append_entry(ledger, entry)


def run_gate(ledger: Path, gate: str, command: list[str], extra_inputs: list[str], cwd: Path) -> int:
    if not command:
        raise SystemExit("BLOCKED: no command given after --")
    inputs = detect_inputs(command, cwd)
    for value in extra_inputs:
        candidate = Path(value)
        if not candidate.is_absolute():
            candidate = cwd / candidate
        if not candidate.is_file():
            raise SystemExit(f"BLOCKED: --input is not a file: {value}")
        inputs.append(candidate)
    # Hash inputs before the command runs so a validator that rewrites its input
    # cannot report a hash the artifact did not have when it was checked.
    pre = {normalize(path): file_digest(path) for path in inputs}
    started = time.monotonic()
    completed = subprocess.run(command, cwd=cwd, text=True, capture_output=True, encoding="utf-8",
                               errors="replace", check=False)
    duration = time.monotonic() - started
    post = {normalize(path): file_digest(path) for path in inputs if path.is_file()}
    rewritten = sorted(path for path in pre if post.get(path) != pre[path])
    sys.stdout.write(completed.stdout)
    sys.stderr.write(completed.stderr)
    reason = None
    exit_code = completed.returncode
    if rewritten:
        reason = "input changed while the check ran: " + ", ".join(rewritten)
        exit_code = exit_code or 1
    entry = {
        "gate": gate,
        "status": "PASS" if exit_code == 0 else "FAIL",
        "exit_code": exit_code,
        "command": command,
        "cwd": normalize(cwd),
        "inputs": [{"path": path, "sha256": digest} for path, digest in pre.items()],
        "stdout_tail": completed.stdout[-TAIL:],
        "stderr_tail": completed.stderr[-TAIL:],
        "duration_s": round(duration, 3),
        "reason": reason,
    }
    entry = append_entry(ledger, entry)
    print(f"LEDGER {entry['status']}: gate={gate} id={entry['id']} -> {ledger}")
    if reason:
        print(f"LEDGER NOTE: {reason}")
    return exit_code


def matches(entry: dict, gate: str, script: str | None, args: list[str], inputs: dict[str, str],
            since: str | None) -> tuple[bool, str]:
    if entry.get("gate") != gate:
        return False, "gate"
    if since and str(entry.get("ts", "")) < since:
        return False, "older than --since"
    command = [str(part) for part in entry.get("command", [])]
    if script:
        names = [Path(part).name.lower() for part in command]
        if script.lower() not in names:
            return False, f"command did not run {script}"
    joined = " ".join(command)
    for text in args:
        if text not in joined:
            return False, f"command lacks {text!r}"
    recorded = {item["path"]: item["sha256"] for item in entry.get("inputs", [])}
    for path, digest in inputs.items():
        if path not in recorded:
            return False, f"input not covered: {path}"
        if recorded[path] != digest:
            return False, f"input changed since the check: {path}"
    return True, ""


def latest_pass(entries: list[dict], gate: str, inputs: list[Path | str] | None = None, script: str | None = None,
                args: list[str] | None = None, since: str | None = None,
                cwd: Path | None = None) -> tuple[dict | None, list[str]]:
    """Return the newest PASS entry satisfying the constraints, plus the reasons others failed."""
    cwd = cwd or Path.cwd()
    wanted: dict[str, str] = {}
    for value in inputs or []:
        candidate = Path(value)
        if not candidate.is_absolute():
            candidate = cwd / candidate
        if not candidate.is_file():
            return None, [f"required input is missing: {value}"]
        wanted[normalize(candidate)] = file_digest(candidate)
    reasons: list[str] = []
    for entry in reversed(entries):
        if entry.get("gate") != gate:
            continue
        ok, why = matches(entry, gate, script, args or [], wanted, since)
        if ok and entry.get("status") == "PASS":
            return entry, reasons
        reasons.append(f"{entry.get('id')}: {entry.get('status')}{(' ' + why) if why else ''}")
    if not reasons:
        reasons.append(f"no entry for gate {gate!r}")
    return None, reasons


def latest_blocker(entries: list[dict], gate: str, since: str | None = None) -> dict | None:
    for entry in reversed(entries):
        if entry.get("gate") == gate and entry.get("status") == "BLOCKED":
            if since and str(entry.get("ts", "")) < since:
                continue
            return entry
    return None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="action", required=True)

    run = sub.add_parser("run", help="execute a command and record its result")
    run.add_argument("--ledger", type=Path, required=True)
    run.add_argument("--gate", required=True)
    run.add_argument("--input", action="append", default=[], help="extra input file to hash")
    run.add_argument("--cwd", type=Path, default=Path.cwd())
    run.add_argument("command", nargs=argparse.REMAINDER)

    verify = sub.add_parser("verify", help="check that a fresh PASS exists for a gate")
    verify.add_argument("--ledger", type=Path, required=True)
    verify.add_argument("--gate", required=True)
    verify.add_argument("--input", action="append", default=[])
    verify.add_argument("--script", help="basename the recorded command must contain")
    verify.add_argument("--arg", action="append", default=[], help="text the recorded command must contain")
    verify.add_argument("--since", help="minimum ts, YYYYMMDDHHmmss")
    verify.add_argument("--cwd", type=Path, default=Path.cwd())

    declare = sub.add_parser("declare", help="record a declared blocker or note for a gate")
    declare.add_argument("--ledger", type=Path, required=True)
    declare.add_argument("--gate", required=True)
    declare.add_argument("--status", choices=("BLOCKED", "NOTE"), default="BLOCKED")
    declare.add_argument("--reason", required=True)

    listing = sub.add_parser("list", help="print recent entries")
    listing.add_argument("--ledger", type=Path, required=True)
    listing.add_argument("--gate")
    listing.add_argument("--limit", type=int, default=20)

    args = parser.parse_args()

    if args.action == "run":
        command = list(args.command)
        if command and command[0] == "--":
            command = command[1:]
        return run_gate(args.ledger, args.gate, command, args.input, args.cwd.resolve())

    if args.action == "verify":
        entries = load_entries(args.ledger)
        entry, reasons = latest_pass(entries, args.gate, args.input, args.script, args.arg, args.since, args.cwd)
        if entry:
            print(f"PASS: gate {args.gate} satisfied by {entry['id']} at {entry['ts']}")
            return 0
        print(f"FAIL: gate {args.gate} has no fresh PASS in {args.ledger}")
        for reason in reasons[:10]:
            print(f"  {reason}")
        return 1

    if args.action == "declare":
        if len(args.reason.strip()) < 20:
            raise SystemExit("BLOCKED: a declared blocker needs a reason of at least 20 characters")
        entry = append_entry(args.ledger, {"gate": args.gate, "status": args.status, "exit_code": None,
                                           "command": [], "cwd": normalize(Path.cwd()), "inputs": [],
                                           "stdout_tail": "", "stderr_tail": "", "duration_s": None,
                                           "reason": args.reason.strip()})
        print(f"LEDGER {args.status}: gate={args.gate} id={entry['id']} -> {args.ledger}")
        return 0

    if args.action == "list":
        entries = load_entries(args.ledger)
        if args.gate:
            entries = [entry for entry in entries if entry.get("gate") == args.gate]
        for entry in entries[-args.limit:]:
            command = " ".join(Path(part).name if i < 2 else part for i, part in enumerate(entry.get("command", [])))
            print(f"{entry.get('ts')} {entry.get('status'):7} {entry.get('gate'):28} {entry.get('id')}  {command[:80]}")
        return 0
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
