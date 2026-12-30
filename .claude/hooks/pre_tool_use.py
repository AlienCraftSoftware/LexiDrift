#!/usr/bin/env python3
"""PreToolUse hook: deny the bypasses the archive's rules have already lost to.

Three classes of edit are refused before they happen, each with the command
that should be used instead:

1. Direct writes to canonical or generated records (weekly tasks.json and
   report.json, app projections, run records, the gate ledger). These must
   flow through the owning script so projections regenerate and the ledger
   stays honest.
2. Any `python-docx` import outside the policy's `docx_import_allowed_dirs`,
   whether in a file being written or inline in a Bash command. Leave the
   list empty to disable this check. (In the host this was extracted from,
   two shipped artifacts were produced by exactly this bypass.)
3. Anything else the policy lists under `protected_paths`.

Decisions are returned as JSON on stdout with exit 0, which Claude Code reads
as a deny with a reason the agent sees. Anything unmatched is allowed.
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import _common  # noqa: E402

DOCX_IMPORT = re.compile(r"(^|[\s;(\"'])(from\s+docx(\.[\w.]+)?\s+import|import\s+docx\b)", re.MULTILINE)
# A write aimed at a canonical weekly record: open(...tasks.json..., 'w'),
# Path(...report.json...).write_text(, or json.dump(..., open(...report.json...)).
# Merely mentioning the filename (in a message, a comment, a heredoc that edits
# another file) must not trip this; the first version did, on its own author.
CANONICAL_WRITE = re.compile(
    r"open\(\s*[^)]*(tasks|report)\.json[^)]*,\s*['\"][wa]"
    r"|(tasks|report)\.json['\"]\s*\)\s*\.write_(text|bytes)\("
    r"|Path\([^)]*(tasks|report)\.json[^)]*\)\.write_(text|bytes)\("
    r"|json\.dump\([^;\n]*(tasks|report)\.json"
)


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


def relative_to_root(root: Path, value: str) -> str | None:
    path = Path(value)
    if not path.is_absolute():
        path = root / path
    try:
        return path.resolve().relative_to(root).as_posix()
    except ValueError:
        return None


def deny(reason: str) -> int:
    print(json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny",
                                             "permissionDecisionReason": reason}}))
    return 0


def check_file_write(root: Path, config: dict, tool_input: dict) -> str | None:
    target = tool_input.get("file_path") or ""
    if not target:
        return None
    relative = relative_to_root(root, target)
    if relative is None:
        return None
    for rule in config.get("protected_paths", []):
        if glob_to_regex(rule["pattern"]).match(relative):
            return f"HARNESS DENY: {relative} is protected. {rule['reason']}"
    content = tool_input.get("content") or tool_input.get("new_string") or ""
    if not content:
        for edit in tool_input.get("edits") or []:
            content += "\n" + str(edit.get("new_string") or "")
    allowed = config.get("docx_import_allowed_dirs", [])
    if relative.endswith(".py") and allowed and DOCX_IMPORT.search(content):
        if not any(relative.startswith(prefix.rstrip("/") + "/") for prefix in allowed):
            return (f"HARNESS DENY: python-docx may only be imported under {', '.join(allowed)}. "
                    "Author content in a structured plan and render through the approved renderer.")
    return None


def check_bash(root: Path, config: dict, tool_input: dict) -> str | None:
    command = tool_input.get("command") or ""
    allowed = config.get("docx_import_allowed_dirs", [])
    if allowed and DOCX_IMPORT.search(command):
        if not any(prefix in command for prefix in allowed):
            return ("HARNESS DENY: inline python-docx use is the banned ad hoc renderer. Put the content in a plan "
                    "and render through the approved renderer.")
    if re.search(r"git\s+commit[^\n]*--no-verify", command):
        return "HARNESS DENY: --no-verify skips the pre-commit gate. Fix the gate or declare a blocker."
    if CANONICAL_WRITE.search(command):
        return ("HARNESS DENY: this command writes a canonical record directly. Use the owning script, "
                "then regenerate the projections.")
    if re.search(r">\s*[\"']?(\./)?(20\d{6}/)?(tasks|report)\.json", command):
        return "HARNESS DENY: shell redirection into a canonical weekly record. Use the owning script."
    return None


def main() -> int:
    root = _common.project_root()
    event = _common.read_event()
    tool = event.get("tool_name") or ""
    tool_input = event.get("tool_input") or {}
    try:
        config = _common.harness_config(root)
    except (OSError, json.JSONDecodeError):
        return 0
    reason = None
    if tool in {"Write", "Edit", "MultiEdit", "NotebookEdit"}:
        reason = check_file_write(root, config, tool_input)
    elif tool in {"Bash", "PowerShell"}:
        reason = check_bash(root, config, tool_input)
    if reason:
        return deny(reason)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
