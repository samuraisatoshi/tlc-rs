#!/usr/bin/env python3
import argparse
import pathlib
import re
import subprocess
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent

PURE_SAFE_ROOTS = [
    "tla-intern/src/lib.rs",
    "tla-syntax/src/lib.rs",
    "tla-pcal/src/lib.rs",
    "tla-sema/src/lib.rs",
    "tla-eval/src/lib.rs",
    "tla-check/src/lib.rs",
    "tla-flat/src/lib.rs",
    "tla-layout/src/lib.rs",
    "tla-seal/src/lib.rs",
    "ext/tla-ext/src/lib.rs",
    "ontology/tla-ontology/src/lib.rs",
    "jit/jit-check/src/main.rs",
]

UNSAFE_ALLOWLIST = {
    "jit/tla-jit/src/runtime.rs",
    "jit/tla-metal/src/engine.rs",
    "jit/tla-metal/src/expand.rs",
    "jit/tla-metal/src/fingerprint.rs",
    "jit/tla-metal/src/hash.rs",
    "jit/tla-metal/src/predicates.rs",
    "jit/tla-metal/src/visited.rs",
    "tla-cli/src/allocator.rs",
    "tla-cli/src/diskspace.rs",
    "tla-cli/src/perfcores.rs",
    "tla-cli/src/priority.rs",
    "tla-msg/src/clock.rs",
    "tla-value/src/fcn_rcd.rs",
    "tla-value/src/fcn_rcd_lookup.rs",
    "tla-value/src/ordinal_sym.rs",
    "tla-value/src/permute.rs",
    "tla-value/src/record.rs",
    "tla-value/src/set_enum.rs",
    "tla-value/src/spin.rs",
    "xtask/src/infra/process_limits.rs",
}

LEGACY_LOC_CAPS = {
    "xtask/src/app/dump_check.rs": 562,
    "xtask/src/cli/bench_check.rs": 815,
}

LAYER_FORBIDDEN = {
    "tla-value": {"tla-eval", "tla-check", "tla-cli", "tla-sema", "tla-syntax"},
    "tla-sema": {"tla-eval", "tla-check", "tla-cli"},
    "tla-eval": {"tla-check", "tla-cli"},
    "tla-check": {"tla-cli"},
}

ISOLATED_PREFIXES = ("jit/", "ext/", "ontology/")
BIDI_CHARS = set(
    [chr(c) for c in range(0x202A, 0x202F)]
    + [chr(c) for c in range(0x2066, 0x206A)]
    + [chr(0x200E), chr(0x200F), chr(0x061C)]
)

AI_TERMS = (
    "".join(["cl", "au", "de"]),
    "".join(["anth", "ropic"]),
    "".join(["co", "pil", "ot"]),
    "".join(["cha", "tg", "pt"]),
    "".join(["op", "en", "ai"]),
    "".join(["ge", "mi", "ni"]),
    "".join(["gr", "ok"]),
    "".join(["cu", "rs", "or"]),
)
AI_TRAILER_RE = re.compile(
    r"(?im)^\s*co-authored-by:.*\b(" + "|".join(AI_TERMS) + r")\b"
)
AI_GEN_RE = re.compile(
    r"(?i)(generated\s+(by|with)\s+(" + "|".join(AI_TERMS) + r")\b)"
)
FORBIDDEN_EXT_TERMS = (
    "".join(["pa", "ra", "bok"]),
    "".join(["ag", "pl"]),
    "".join(["ma", "ns"]),
)
FORBIDDEN_LICENSE_RE = re.compile(r"(?i)\b(" + "|".join(FORBIDDEN_EXT_TERMS) + r")\b")


def strip_rust_strings_and_comments(text: str, keep_comments: bool = False) -> str:
    out = []
    i = 0
    n = len(text)
    while i < n:
        ch = text[i]
        if ch == "r" and i + 1 < n and text[i + 1] in ('"', "#"):
            j = i + 1
            hashes = 0
            while j < n and text[j] == "#":
                hashes += 1
                j += 1
            if j < n and text[j] == '"':
                end_seq = '"' + ("#" * hashes)
                end = text.find(end_seq, j + 1)
                i = n if end == -1 else end + len(end_seq)
                out.append('""')
                continue
        if ch == '"':
            i += 1
            while i < n:
                if text[i] == "\\":
                    i += 2
                    continue
                if text[i] == '"':
                    i += 1
                    break
                i += 1
            out.append('""')
            continue
        if ch == "'" and i + 1 < n:
            if text[i + 1] == "\\" and i + 2 < n:
                end = text.find("'", i + 2)
                if end != -1 and end - i <= 10:
                    i = end + 1
                    out.append("''")
                    continue
            if i + 2 < n and text[i + 2] == "'":
                i += 3
                out.append("''")
                continue
        if ch == "/" and i + 1 < n and text[i + 1] == "/":
            end = text.find("\n", i)
            if keep_comments:
                out.append(text[i:] if end == -1 else text[i:end])
            i = n if end == -1 else end
            continue
        if ch == "/" and i + 1 < n and text[i + 1] == "*":
            depth = 1
            j = i + 2
            while j < n and depth > 0:
                if text[j] == "/" and j + 1 < n and text[j + 1] == "*":
                    depth += 1
                    j += 2
                elif text[j] == "*" and j + 1 < n and text[j + 1] == "/":
                    depth -= 1
                    j += 2
                else:
                    j += 1
            if keep_comments:
                out.append(text[i:j])
            else:
                out.append(" ")
            i = j
            continue
        out.append(ch)
        i += 1
    return "".join(out)


def rust_source_files() -> list[pathlib.Path]:
    patterns = [
        "tla-*/src",
        "jit/*/src",
        "ext/*/src",
        "ontology/*/src",
        "xtask/src",
    ]
    files = []
    for pat in patterns:
        for base in sorted(ROOT.glob(pat)):
            if not base.is_dir():
                continue
            for path in sorted(base.rglob("*.rs")):
                files.append(path)
    return files


def check_loc() -> list[str]:
    errors = []
    for path in rust_source_files():
        rel = path.relative_to(ROOT).as_posix()
        count = sum(1 for _ in path.open("r", encoding="utf-8"))
        cap = LEGACY_LOC_CAPS.get(rel, 540)
        if count > cap:
            errors.append(f"LOC: {rel} has {count} lines (cap {cap})")
    return errors


def check_unsafe_and_forbid() -> list[str]:
    errors = []
    for rel in PURE_SAFE_ROOTS:
        path = ROOT / rel
        if not path.is_file():
            errors.append(f"FORBID: missing crate root {rel}")
            continue
        text = path.read_text(encoding="utf-8")
        if "#![forbid(unsafe_code)]" not in text:
            errors.append(f"FORBID: {rel} lacks #![forbid(unsafe_code)]")
    unsafe_re = re.compile(r"\bunsafe\b")
    for path in rust_source_files():
        rel = path.relative_to(ROOT).as_posix()
        cleaned = strip_rust_strings_and_comments(path.read_text(encoding="utf-8"))
        if unsafe_re.search(cleaned) and rel not in UNSAFE_ALLOWLIST:
            errors.append(f"UNSAFE: unauthorized unsafe in {rel}")
    return errors


def check_refcell_reentrancy() -> list[str]:
    roots = [
        ROOT / "tla-value/src",
        ROOT / "tla-eval/src",
        ROOT / "tla-check/src",
    ]
    risky_call_re = re.compile(
        r"(?:unshared_copy|deep_copy|\.fingerprint\s*\(|\.compare_to\s*\(|\.equals\s*\(|\.normalize\s*\(|\.permute\s*\(|\.eval\s*\()"
    )
    let_borrow_re = re.compile(
        r"\blet\s+(?:mut\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*=\s*[^;]*\.borrow(?:_mut)?\s*\("
    )
    single_borrow_re = re.compile(r"\.borrow(?:_mut)?\s*\([^;]*;")
    errors = []
    for root in roots:
        if not root.is_dir():
            continue
        for path in sorted(root.rglob("*.rs")):
            text = path.read_text(encoding="utf-8")
            if "thread_local!" not in text or "RefCell" not in text:
                continue
            code = strip_rust_strings_and_comments(text)
            rel = path.relative_to(ROOT).as_posix()
            for match in single_borrow_re.finditer(code):
                if risky_call_re.search(match.group(0)):
                    errors.append(f"REFCELL: {rel} single-statement borrow calls risky fn")
            for match in let_borrow_re.finditer(code):
                var = match.group(1)
                start = match.end()
                depth = 0
                end = len(code)
                for idx in range(start, len(code)):
                    if code[idx] == "{":
                        depth += 1
                    elif code[idx] == "}":
                        if depth == 0:
                            end = idx
                            break
                        depth -= 1
                scope = code[start:end]
                drop_m = re.search(rf"\bdrop\s*\(\s*{re.escape(var)}\s*\)", scope)
                if drop_m:
                    scope = scope[: drop_m.start()]
                if risky_call_re.search(scope):
                    errors.append(f"REFCELL: {rel} guard '{var}' held across risky call")
    return errors


DOMAIN_CRATES = {
    "tla-intern",
    "tla-msg",
    "tla-value",
    "tla-layout",
    "tla-flat",
    "tla-syntax",
    "tla-sema",
    "tla-eval",
    "tla-check",
    "tla-seal",
    "tla-pcal",
    "xtask",
}

ADAPTER_MEMBERS = {
    "jit/tla-jit",
    "jit/tla-metal",
    "jit/jit-check",
    "ext/tla-ext",
    "ontology/tla-ontology",
}


def iter_dep_sections(data: dict):
    for sec in ("dependencies", "dev-dependencies", "build-dependencies"):
        yield sec, data.get(sec, {})
    for target, tdata in data.get("target", {}).items():
        if not isinstance(tdata, dict):
            continue
        for sec in ("dependencies", "dev-dependencies", "build-dependencies"):
            yield f"target.{target}.{sec}", tdata.get(sec, {})


def check_hexagonal_dag_and_supply_chain() -> list[str]:
    errors = []
    lock_path = ROOT / "Cargo.lock"
    if not lock_path.is_file():
        errors.append("CORE-LOCK: missing root Cargo.lock")
    deny_path = ROOT / "deny.toml"
    if not deny_path.is_file():
        errors.append("DENY: missing root deny.toml")
    else:
        deny_data = tomllib.loads(deny_path.read_text(encoding="utf-8"))
        if deny_data.get("bans", {}).get("wildcards") != "deny":
            errors.append("DENY: [bans].wildcards must be 'deny'")

    root_manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    members = root_manifest.get("workspace", {}).get("members", [])
    for member in members:
        manifest_path = ROOT / member / "Cargo.toml"
        data = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
        pkg = data.get("package", {}).get("name", member)
        if pkg in DOMAIN_CRATES or pkg == "tla-cli":
            for sec, deps in iter_dep_sections(data):
                for dep, spec in deps.items():
                    if not isinstance(spec, dict) or "path" not in spec:
                        errors.append(f"CORE-DEP: {member} {sec}.{dep} is non-path")
                        continue
                    dep_path = spec["path"].replace("\\", "/")
                    if pkg in DOMAIN_CRATES and any(
                        f"/{p}" in f"/{dep_path}" for p in ISOLATED_PREFIXES
                    ):
                        errors.append(f"CORE-DEP: {member} depends on adapter crate {dep}")
                    if (
                        pkg in DOMAIN_CRATES
                        and sec == "dependencies"
                        and dep in LAYER_FORBIDDEN.get(pkg, set())
                    ):
                        errors.append(f"LAYER: {pkg} must not depend on {dep}")
        elif member in ADAPTER_MEMBERS:
            for sec, deps in iter_dep_sections(data):
                for dep, spec in deps.items():
                    if isinstance(spec, dict) and "path" in spec:
                        continue
                    version = spec if isinstance(spec, str) else spec.get("version", "")
                    if not version.startswith("="):
                        errors.append(
                            f"PIN: {member}/Cargo.toml {sec}.{dep} version '{version}' must start with '='"
                        )
    return errors


def check_skills() -> list[str]:
    errors = []
    skill_md = ROOT / ".agents/skills/tlc-rs/SKILL.md"
    if skill_md.is_file():
        lines = sum(1 for _ in skill_md.open("r", encoding="utf-8"))
        if lines > 45:
            errors.append(f"SKILL: {skill_md.relative_to(ROOT)} has {lines} lines (cap 45)")
    refs_dir = ROOT / ".agents/skills/tlc-rs/references"
    if refs_dir.is_dir():
        for ref in sorted(refs_dir.rglob("*.md")):
            lines = sum(1 for _ in ref.open("r", encoding="utf-8"))
            if lines > 75:
                errors.append(f"SKILL-REF: {ref.relative_to(ROOT)} has {lines} lines (cap 75)")
    return errors


def git_output(args: list[str]) -> str:
    res = subprocess.run(
        ["git", *args],
        cwd=ROOT,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        check=True,
    )
    return res.stdout


def added_rust_has_comment(line: str) -> bool:
    stripped = strip_rust_strings_and_comments(line, keep_comments=False)
    if stripped != line:
        if strip_rust_strings_and_comments(line, keep_comments=True) != stripped:
            return True
    cleaned = strip_rust_strings_and_comments(line, keep_comments=True)
    return "//" in cleaned or "/*" in cleaned or "*/" in cleaned


def check_diff_comments_and_attribution(staged: bool, base: str | None) -> list[str]:
    errors = []
    if staged:
        diff = git_output(["diff", "--cached", "-U0", "--diff-filter=ACMR"])
    elif base:
        diff = git_output(["diff", f"{base}...HEAD", "-U0", "--diff-filter=ACMR"])
    else:
        return errors

    current_file = None
    skip_ai_files = {"scripts/governance-check.py", "AGENTS.md"}
    for raw in diff.splitlines():
        if raw.startswith("+++ b/"):
            current_file = raw[6:]
            continue
        if raw.startswith("+++ /dev/null"):
            current_file = None
            continue
        if not raw.startswith("+") or raw.startswith("+++") or current_file is None:
            continue
        added = raw[1:]
        if any(ch in BIDI_CHARS for ch in added):
            errors.append(f"BIDI: control char added in {current_file}")
        if (
            current_file not in skip_ai_files
            and not current_file.startswith("obsidian-vault/")
            and (AI_TRAILER_RE.search(added) or AI_GEN_RE.search(added))
        ):
            errors.append(f"ATTRIBUTION: forbidden marker added in {current_file}")
        if current_file.endswith(".rs"):
            no_str = strip_rust_strings_and_comments(added, keep_comments=True)
            if "//" in no_str or "/*" in no_str or "*/" in no_str:
                errors.append(f"COMMENT: added Rust comment in {current_file}: {added.strip()}")

    if base:
        msgs = git_output(["log", f"{base}..HEAD", "--format=%B"])
        if AI_TRAILER_RE.search(msgs) or AI_GEN_RE.search(msgs):
            errors.append("ATTRIBUTION: forbidden marker in commit message")
    return errors


def check_tracked_bidi() -> list[str]:
    errors = []
    files = git_output(["ls-files"]).splitlines()
    for rel in files:
        path = ROOT / rel
        if not path.is_file():
            continue
        try:
            data = path.read_bytes()
        except OSError:
            continue
        if b"\x00" in data[:1024]:
            continue
        text = data.decode("utf-8", errors="ignore")
        if any(ch in BIDI_CHARS for ch in text):
            errors.append(f"BIDI: control char found in {rel}")
    return errors


def check_license_firewall() -> list[str]:
    errors = []
    targets: list[pathlib.Path] = list(rust_source_files())
    for cargo in sorted(ROOT.rglob("Cargo.toml")):
        rel = cargo.relative_to(ROOT).as_posix()
        if rel.startswith(("target/", ".git/")):
            continue
        targets.append(cargo)
    deny_toml = ROOT / "deny.toml"
    if deny_toml.is_file():
        targets.append(deny_toml)
    for path in targets:
        rel = path.relative_to(ROOT).as_posix()
        text = path.read_text(encoding="utf-8", errors="ignore")
        for match in FORBIDDEN_LICENSE_RE.finditer(text):
            errors.append(
                f"LICENSE_FIREWALL: forbidden external or AGPL term '{match.group(0)}' in {rel}"
            )
            break
    return errors


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--staged", action="store_true")
    parser.add_argument("--base", default=None)
    args = parser.parse_args()

    errors = []
    errors.extend(check_loc())
    errors.extend(check_unsafe_and_forbid())
    errors.extend(check_refcell_reentrancy())
    errors.extend(check_hexagonal_dag_and_supply_chain())
    errors.extend(check_license_firewall())
    errors.extend(check_skills())
    errors.extend(check_tracked_bidi())
    errors.extend(check_diff_comments_and_attribution(args.staged, args.base))

    if errors:
        print(f"GOVERNANCE_CHECK_FAILED ({len(errors)} violations):", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print("GOVERNANCE_CHECK_OK (0 violations)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
