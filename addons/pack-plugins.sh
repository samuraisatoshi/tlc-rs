#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RAW_OUT="${1:-$ROOT/target/addons-dist}"

python3 - "$ROOT" "$RAW_OUT" "${TLCRS_BIN:-}" <<'PY'
import json
import os
import pathlib
import shutil
import sys
import tempfile

root = pathlib.Path(sys.argv[1]).resolve()
raw_out = sys.argv[2].strip()
tlcrs_bin = sys.argv[3].strip()

if not raw_out or raw_out.startswith("-") or "\x00" in raw_out:
    sys.stderr.write(f"Error: invalid output directory argument: {raw_out!r}\n")
    raise SystemExit(1)

raw_path = pathlib.Path(raw_out)
if ".." in raw_path.parts or raw_path.name in ("", "."):
    sys.stderr.write(f"Error: parent traversal is not allowed in output path: {raw_out}\n")
    raise SystemExit(1)
if raw_path.is_symlink():
    sys.stderr.write(f"Error: output path must not be a symlink: {raw_out}\n")
    raise SystemExit(1)

out_abs = (root / raw_path) if not raw_path.is_absolute() else raw_path
parent_real = out_abs.parent.resolve()
out_real = parent_real / out_abs.name

target_root = (root / "target").resolve()
tmp_root = pathlib.Path(tempfile.gettempdir()).resolve()

def is_strict_subpath(child: pathlib.Path, base: pathlib.Path) -> bool:
    try:
        rel = child.relative_to(base)
        return len(rel.parts) >= 1
    except ValueError:
        return False

if not (is_strict_subpath(out_real, target_root) or is_strict_subpath(out_real, tmp_root)):
    sys.stderr.write(
        f"Error: output directory must reside inside {target_root} or {tmp_root} (got {out_real})\n"
    )
    raise SystemExit(1)

sentinel_name = ".tlcrs-pack-sentinel"
if out_real.exists():
    if out_real.is_symlink() or not out_real.is_dir():
        sys.stderr.write(f"Error: output path is not a regular directory: {out_real}\n")
        raise SystemExit(1)
    entries = list(out_real.iterdir())
    if entries and not (out_real / sentinel_name).is_file():
        sys.stderr.write(
            f"Error: refusing to overwrite non-empty directory without {sentinel_name}: {out_real}\n"
        )
        raise SystemExit(1)
    shutil.rmtree(out_real)

skill_src = root / ".agents" / "skills" / "tlc-rs"
plugins_src = root / "addons" / "plugins"
if not (skill_src / "SKILL.md").is_file():
    sys.stderr.write(f"Error: missing single-source skill at {skill_src / 'SKILL.md'}\n")
    raise SystemExit(1)

def copy_no_symlinks(src: pathlib.Path, dst: pathlib.Path) -> None:
    for item in src.rglob("*"):
        if item.is_symlink():
            raise RuntimeError(f"refusing symlink in source bundle: {item}")
    shutil.copytree(src, dst, dirs_exist_ok=True)

out_real.mkdir(parents=True, exist_ok=True)
(out_real / sentinel_name).write_text("tlc-rs-addons-pack\n", encoding="utf-8")

for host in ("antigravity", "grok", "codex", "hermes", "cursor"):
    dest = out_real / host
    copy_no_symlinks(plugins_src / host, dest)
    copy_no_symlinks(skill_src, dest / "skills" / "tlc-rs")
    if tlcrs_bin:
        for p in dest.rglob("*.json"):
            if p.is_symlink():
                raise RuntimeError(f"refusing symlink in destination: {p}")
            if p.name in ("mcp_config.json", ".mcp.json", "mcp.json"):
                data = json.loads(p.read_text(encoding="utf-8"))
                if "mcpServers" in data and "tlc-rs" in data["mcpServers"]:
                    data["mcpServers"]["tlc-rs"]["command"] = tlcrs_bin
                    p.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
        for yml in dest.rglob("*.yaml"):
            if yml.is_symlink():
                raise RuntimeError(f"refusing symlink in destination: {yml}")
            txt = yml.read_text(encoding="utf-8")
            esc = json.dumps(tlcrs_bin)
            txt = txt.replace("command: tlc-rs", f"command: {esc}")
            txt = txt.replace('command: "tlc-rs"', f"command: {esc}")
            yml.write_text(txt, encoding="utf-8")
    print(f"[pack-plugins] built {dest}")
PY
