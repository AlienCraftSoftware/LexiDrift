#!/usr/bin/env python3
"""Stop hook: refuse to end the turn while a required gate has not run.

Reads the session state the SessionStart hook wrote, asks harness_status.py
which gates are unsatisfied for files modified since the session started, and
blocks the stop with the exact commands still owed. A declared blocker
satisfies a gate and is echoed so the final message can carry it.

Loop guard: after `max_stop_blocks` blocks in one session the hook lets the
stop through and prints that the gate is unresolved, so an agent that cannot
satisfy a gate is stopped by a human instead of looping forever. The count is
in the state file, not in memory, so it survives the agent's retries.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import _common  # noqa: E402


def main() -> int:
    root = _common.project_root()
    event = _common.read_event()
    session_id = str(event.get("session_id") or "unknown")
    config = _common.harness_config(root)
    state = _common.load_state(root, session_id)
    since = state.get("started") if state else None

    code, payload, raw = _common.run_status(root, "stop", since)
    if payload is None:
        print(f"HARNESS: status engine failed; not blocking.\n{raw}")
        return 0

    blockers = payload.get("declared_blockers", [])
    unsatisfied = payload.get("unsatisfied", [])
    if not unsatisfied:
        if blockers:
            lines = ["HARNESS: stop allowed with declared blockers. State them in the final message:"]
            lines += [f"  - {item['gate']} for {item['file']}: {item['detail']}" for item in blockers]
            print("\n".join(lines))
        return 0

    blocks = int((state or {}).get("blocks", 0)) + 1
    if state is not None:
        state["blocks"] = blocks
        _common.save_state(root, session_id, state)
    limit = int(config.get("max_stop_blocks", 3))

    lines = []
    seen: set[tuple[str, str]] = set()
    for item in unsatisfied:
        key = (item["gate"], item["file"])
        if key in seen:
            continue
        seen.add(key)
        lines.append(f"- {item['gate']} for {item['file']}: {item['detail']}")
        if item.get("hint"):
            lines.append(f"    run: {item['hint']}")
    summary = "\n".join(lines[:40])

    if blocks > limit:
        print(f"HARNESS: gate still unsatisfied after {limit} blocks; allowing the stop. "
              f"Report this plainly as FAIL, not as done:\n{summary}")
        return 0

    reason = (
        f"HARNESS STOP GATE ({blocks}/{limit}): files changed this session still have "
        f"{len(seen)} unsatisfied gate requirement(s). Run the commands below (each writes a validator entry to "
        f"{payload.get('ledger')}), fix anything that fails, then finish. If a check genuinely cannot run, declare it: "
        f"python {_common.script_dir(root)}/harness_status.py --archive-root . --declare-blocker <gate> --reason \"...\" "
        f"and state the blocker in your final message.\n{summary}"
    )
    print(json.dumps({"decision": "block", "reason": reason}))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
