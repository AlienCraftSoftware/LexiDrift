#!/usr/bin/env python3
"""SessionStart hook: open the session's harness state and brief the agent.

Writes a state file (session start stamp, block counter) that the Stop hook
reads, then prints context Claude receives at the start of the session: which
gates are enforced and how, which skills the archive requires, and anything in
the working tree that is already waiting on a gate.
"""
from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import _common  # noqa: E402


def main() -> int:
    root = _common.project_root()
    event = _common.read_event()
    session_id = str(event.get("session_id") or "unknown")
    source = str(event.get("source") or "startup")

    state = _common.load_state(root, session_id)
    if state is None or source in {"startup", "clear"}:
        state = {"session_id": session_id, "started": _common.now_stamp(), "blocks": 0, "source": source}
        _common.save_state(root, session_id, state)

    config = _common.harness_config(root)
    lines = [
        "HARNESS ACTIVE for this repository (harness.json policy).",
        f"Session {session_id} started {state['started']}. The Stop hook will refuse to end a turn while a "
        "gate for a file changed in this session has no validator-written PASS in the gate ledger "
        f"({config['ledger'].replace('{week}', 'YYYYMMDD')}).",
        "",
        "Satisfy a gate by running the validator THROUGH the ledger, never by asserting it:",
        f"  python {_common.script_dir(root)}/gate_ledger.py run --ledger <ledger> --gate <gate> -- python <validator> <args>",
        f"  python {_common.script_dir(root)}/harness_status.py --archive-root . --mode report      (what is still missing)",
        f"If a check truly cannot run: python {_common.script_dir(root)}/harness_status.py --archive-root . "
        "--declare-blocker <gate> --reason \"...\"  and say so in the final message.",
        "",
        "Hooks also deny direct writes to the protected paths listed in the policy.",
        "",
        "Required skills: " + (", ".join(config.get("required_skills", [])) or "none declared") + ".",
    ]

    code, payload, _ = _common.run_status(root, "report", None)
    if payload is not None:
        unsatisfied = payload.get("unsatisfied", [])
        if unsatisfied:
            lines.append("")
            lines.append(f"Working tree already has {len(unsatisfied)} unsatisfied gate requirement(s) from earlier work "
                         "(not blocking this session until those files change again):")
            seen: set[str] = set()
            for item in unsatisfied:
                key = f"{item['gate']} {item['file']}"
                if key in seen:
                    continue
                seen.add(key)
                lines.append(f"  - {item['gate']}: {item['file']}")
                if len(seen) >= 10:
                    lines.append(f"  ... {len(unsatisfied) - 10} more; run python {_common.script_dir(root)}/harness_status.py --archive-root . --mode report")
                    break
    print("\n".join(lines))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
