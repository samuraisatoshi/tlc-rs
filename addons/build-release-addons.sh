#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TAG="${1:-}"
OUT_DIR="${2:-$ROOT/target/release-addons}"

python3 - "$ROOT" "$TAG" "$OUT_DIR" <<'PY'
import os
import pathlib
import re
import shutil
import sys
import tarfile
import tempfile

root = pathlib.Path(sys.argv[1]).resolve()
tag = sys.argv[2].strip()
raw_out = sys.argv[3].strip()

if not re.match(r"^v[0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9.]+)?$", tag):
    sys.stderr.write(f"Error: invalid release tag '{tag}' (expected e.g. v0.5.0)\n")
    raise SystemExit(1)

if not raw_out or raw_out.startswith("-") or "\x00" in raw_out:
    sys.stderr.write(f"Error: invalid output directory: {raw_out!r}\n")
    raise SystemExit(1)

out_path = pathlib.Path(raw_out)
if ".." in out_path.parts or out_path.is_symlink():
    sys.stderr.write(f"Error: unsafe output path: {raw_out}\n")
    raise SystemExit(1)

out_real = ((root / out_path) if not out_path.is_absolute() else out_path).parent.resolve() / out_path.name
out_real.mkdir(parents=True, exist_ok=True)

pkg_name = f"tlc-rs-addons-{tag}"
with tempfile.TemporaryDirectory(prefix="tlcrs-addons-stage-") as tmp:
    stage = pathlib.Path(tmp) / pkg_name
    (stage / "bin").mkdir(parents=True)

    def copy_clean(src: pathlib.Path, dst: pathlib.Path) -> None:
        for p in src.rglob("*"):
            if p.is_symlink():
                raise RuntimeError(f"Refusing symlink in source tree: {p}")
        shutil.copytree(src, dst, dirs_exist_ok=True)

    copy_clean(root / "addons" / "plugins", stage / "plugins")
    copy_clean(root / ".agents" / "skills" / "tlc-rs", stage / "skill")
    copy_clean(root / "addons" / "mcp-proxy", stage / "mcp-proxy")

    shutil.copyfile(root / "addons" / "tlc-rs-plugin", stage / "bin" / "tlc-rs-plugin")
    shutil.copyfile(
        root / "addons" / "statechart" / "trace-to-mermaid.py",
        stage / "bin" / "tlc-rs-mermaid",
    )
    os.chmod(stage / "bin" / "tlc-rs-plugin", 0o755)
    os.chmod(stage / "bin" / "tlc-rs-mermaid", 0o755)

    archive_path = out_real / f"{pkg_name}.tar.gz"
    with tarfile.open(archive_path, "w:gz") as tf:
        tf.add(stage, arcname=pkg_name)

    install_dst = out_real / "install.sh"
    shutil.copyfile(root / "addons" / "install.sh", install_dst)
    os.chmod(install_dst, 0o755)
    print(f"[build-release-addons] wrote {archive_path} and {install_dst}")
PY
