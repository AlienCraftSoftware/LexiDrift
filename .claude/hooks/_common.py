"""Shared helpers for the Claude Code hooks in this folder.

Each hook reads one JSON object from stdin, decides, and writes a JSON
decision to stdout. The archive root is taken from CLAUDE_PROJECT_DIR when
Claude Code provides it, otherwise from this file's location, so the hooks
work whatever the shell's current directory is.
"""
from __future__ import annotations

import json
import os
import subprocess
import sys
from datetime import datetime
from pathlib import Path

STAMP = "%Y%m%d%H%M%S"


def project_root() -> Path:
    env = os.environ.get("CLAUDE_PROJECT_DIR")
    if env and Path(env).is_dir():
        return Path(env).resolve()
    # .claude may be a junction into .agents/claude, so a fixed parent count is wrong.
    here = Path(__file__).resolve()
    # Candidates in order: a bare harness.json would otherwise match inside .agents.
    for candidate in CONFIG_CANDIDATES:
        for parent in here.parents:
            if (parent / candidate).is_file():
                return parent
    return here.parents[2]


def read_event() -> dict:
    raw = sys.stdin.read()
    if not raw.strip():
        return {}
    try:
        return json.loads(raw)
    except json.JSONDecodeError:
        return {}


CONFIG_CANDIDATES = (".config/harness.json", ".agents/harness.json", "harness.json")
STATUS_ENGINE = ("scripts/harness_status.py", ".agents/scripts/harness_status.py")


def script_dir(root: Path) -> str:
    """Repo-relative folder holding the harness scripts, for messages."""
    found = next((rel for rel in STATUS_ENGINE if (root / rel).is_file()), STATUS_ENGINE[0])
    return found.rsplit("/", 1)[0]


def harness_config(root: Path) -> dict:
    for candidate in CONFIG_CANDIDATES:
        path = root / candidate
        if path.is_file():
            return json.loads(path.read_text(encoding="utf-8"))
    raise FileNotFoundError("no harness policy; expected one of " + ", ".join(CONFIG_CANDIDATES))


def state_dir(root: Path) -> Path:
    config = harness_config(root)
    value = config["session_state_dir"]
    for key in ("temp_root", "state_root"):
        if key in config:
            value = value.replace("{" + key + "}", str(config[key]))
    path = Path(value)
    return path if path.is_absolute() else (root / path).resolve()


def state_path(root: Path, session_id: str) -> Path:
    safe = "".join(ch for ch in session_id if ch.isalnum() or ch in "-_") or "unknown"
    return state_dir(root) / f"{safe}.json"


def load_state(root: Path, session_id: str) -> dict | None:
    path = state_path(root, session_id)
    if not path.is_file():
        return None
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError:
        return None


def save_state(root: Path, session_id: str, state: dict) -> None:
    path = state_path(root, session_id)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(state, indent=1) + "\n", encoding="utf-8")


def run_status(root: Path, mode: str, since: str | None) -> tuple[int, dict | None, str]:
    engine = next((root / rel for rel in STATUS_ENGINE if (root / rel).is_file()), None)
    if engine is None:
        return 1, None, "harness_status.py not found under " + ", ".join(STATUS_ENGINE)
    command = [sys.executable, str(engine), "--archive-root", str(root), "--mode", mode, "--json"]
    if since:
        command += ["--session-start", since]
    completed = subprocess.run(command, cwd=root, text=True, capture_output=True, encoding="utf-8",
                               errors="replace", check=False)
    try:
        payload = json.loads(completed.stdout)
    except json.JSONDecodeError:
        payload = None
    return completed.returncode, payload, (completed.stdout + completed.stderr)[-3000:]


def now_stamp() -> str:
    return datetime.now().strftime(STAMP)
