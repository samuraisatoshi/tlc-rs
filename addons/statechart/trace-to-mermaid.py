#!/usr/bin/env python3
import json
import pathlib
import re
import sys

MAX_INPUT_BYTES = 8 * 1024 * 1024
MAX_ITEMS = 512

UNSAFE_CHARS_RE = re.compile(r'[\x00-\x1f\x7f"\'`<>%;:\\{}\[\]]+')


def clean_label(value: object, limit: int = 56) -> str:
    if value is None:
        return "-"
    text = str(value).replace("-->", "->")
    compact = re.sub(r"\s+", " ", UNSAFE_CHARS_RE.sub(" ", text)).strip()
    if not compact:
        return "-"
    if len(compact) <= limit:
        return compact
    return compact[: limit - 3] + "..."


def safe_step_id(raw: object, fallback: int) -> int:
    if isinstance(raw, int) and not isinstance(raw, bool) and 0 <= raw <= 1_000_000:
        return raw
    return fallback


def from_trace_json(data: dict) -> str:
    lines = ["stateDiagram-v2"]
    verdict = clean_label(data.get("verdict", "UNKNOWN"), 32)
    prop = data.get("violated_property")
    raw_steps = data.get("steps")
    steps = raw_steps[:MAX_ITEMS] if isinstance(raw_steps, list) else []
    lasso = data.get("lasso_start_step")

    if not steps:
        lines.append(f'    state "{verdict}" as S0')
        lines.append("    [*] --> S0")
        return "\n".join(lines) + "\n"

    step_ids = []
    for pos, item in enumerate(steps, start=1):
        if not isinstance(item, dict):
            continue
        idx = safe_step_id(item.get("step"), pos)
        step_ids.append((idx, item))
        changes = item.get("changes")
        if isinstance(changes, dict) and changes:
            pairs = [
                f"{clean_label(k, 24)}={clean_label(v, 24)}"
                for k, v in list(changes.items())[:4]
            ]
            summary = ", ".join(pairs)
        else:
            summary = "unchanged"
        lines.append(f'    state "Step {idx} - {clean_label(summary)}" as S{idx}')

    if not step_ids:
        lines.append(f'    state "{verdict}" as S0')
        lines.append("    [*] --> S0")
        return "\n".join(lines) + "\n"

    first_id, first_item = step_ids[0]
    first_act = clean_label(first_item.get("action", "Init"), 32)
    lines.append(f"    [*] --> S{first_id} : {first_act}")

    for (p_id, _), (c_id, cur) in zip(step_ids, step_ids[1:]):
        act = clean_label(cur.get("action", "Step"), 36)
        lines.append(f"    S{p_id} --> S{c_id} : {act}")

    last_id = step_ids[-1][0]
    valid_ids = {sid for sid, _ in step_ids}
    if isinstance(lasso, int) and not isinstance(lasso, bool) and lasso in valid_ids:
        lines.append(f"    S{last_id} --> S{lasso} : Back-edge (LASSO)")
    elif prop is not None and str(prop).strip():
        lines.append(
            f"    note right of S{last_id} : Violated {clean_label(prop, 40)} ({verdict})"
        )

    return "\n".join(lines) + "\n"


def from_dot(raw: str) -> str:
    lines = ["stateDiagram-v2"]
    node_re = re.compile(r'^\s*(-?\d+)\s*\[label="((?:\\.|[^"\\])*)"')
    edge_re = re.compile(r"^\s*(-?\d+)\s*->\s*(-?\d+)")
    seen_nodes = {}
    edges = []

    for line in raw.splitlines():
        m_node = node_re.match(line)
        if m_node and len(seen_nodes) < MAX_ITEMS:
            nid_raw, label_raw = m_node.group(1), m_node.group(2)
            nid = "N_" + nid_raw.replace("-", "m")
            label = clean_label(label_raw.replace("\\n", " "))
            seen_nodes[nid] = label
            continue
        m_edge = edge_re.match(line)
        if m_edge and len(edges) < MAX_ITEMS:
            src = "N_" + m_edge.group(1).replace("-", "m")
            dst = "N_" + m_edge.group(2).replace("-", "m")
            edges.append((src, dst))

    for nid, label in seen_nodes.items():
        lines.append(f'    state "{label}" as {nid}')
    for src, dst in edges:
        if src in seen_nodes and dst in seen_nodes:
            lines.append(f"    {src} --> {dst}")

    return "\n".join(lines) + "\n"


def main() -> int:
    if len(sys.argv) != 2:
        sys.stderr.write("Usage: trace-to-mermaid.py <trace.json | states.dot>\n")
        return 1
    path = pathlib.Path(sys.argv[1])
    if not path.is_file():
        sys.stderr.write(f"Error: input must be an existing regular file: {path}\n")
        return 1
    size = path.stat().st_size
    if size > MAX_INPUT_BYTES:
        sys.stderr.write(f"Error: input exceeds 8 MiB limit ({size} bytes)\n")
        return 1
    raw = path.read_text(encoding="utf-8")
    stripped = raw.lstrip()
    if stripped.startswith(("{", "[", '"')) or stripped in ("null", "true", "false"):
        try:
            parsed = json.loads(raw)
        except json.JSONDecodeError as exc:
            sys.stderr.write(f"Error: invalid JSON input: {exc}\n")
            return 1
        if not isinstance(parsed, dict):
            sys.stderr.write("Error: trace JSON root must be a JSON object\n")
            return 1
        sys.stdout.write(from_trace_json(parsed))
    else:
        sys.stdout.write(from_dot(raw))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
