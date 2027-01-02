#!/usr/bin/env python3
import argparse
import pathlib
import re
import sys

TAG_RE = re.compile(r"^v([0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9.]+)?)$")
REPO_RE = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$")
SHA_RE = re.compile(r"^[0-9a-f]{64}$")

CONDA_PLATFORMS = (
    ("osx-arm64", "aarch64-apple-darwin", "tar.gz"),
    ("osx-64", "x86_64-apple-darwin", "tar.gz"),
    ("linux-64", "x86_64-unknown-linux-gnu", "tar.gz"),
    ("linux-aarch64", "aarch64-unknown-linux-gnu", "tar.gz"),
    ("win-64", "x86_64-pc-windows-msvc", "zip"),
)

DEFAULT_SOURCE_SHA_PLACEHOLDER = "REPLACE_WITH_SOURCE_TAG_TARBALL_SHA256"


def parse_sums(sums_path: pathlib.Path) -> dict[str, str]:
    if sums_path.is_symlink():
        raise ValueError(f"Checksums file must not be a symlink: {sums_path}")
    mapping: dict[str, str] = {}
    for line in sums_path.read_text(encoding="utf-8").splitlines():
        parts = line.strip().split()
        if len(parts) >= 2:
            digest = parts[0].lower()
            name = parts[1].lstrip("*")
            if not SHA_RE.match(digest):
                raise ValueError(f"Invalid SHA-256 digest for {name}: {digest}")
            mapping[name] = digest
    return mapping


def req_sha(sums: dict[str, str], asset: str) -> str:
    if asset not in sums:
        raise ValueError(f"Missing required release asset in SHA256SUMS.txt: {asset}")
    return sums[asset]


def render_binary_recipe(
    repo: str,
    tag: str,
    version: str,
    sums: dict[str, str],
    dist_dir: pathlib.Path | None,
) -> str:
    base_url = (
        dist_dir.as_uri().rstrip("/")
        if dist_dir is not None
        else f"https://github.com/{repo}/releases/download/{tag}"
    )
    source_blocks: list[str] = []
    for subdir, target, ext in CONDA_PLATFORMS:
        asset = f"tlc-rs-{tag}-{target}.{ext}"
        digest = req_sha(sums, asset)
        source_blocks.append(
            f'  - if: target_platform == "{subdir}"\n'
            f"    then:\n"
            f'      url: "{base_url}/{asset}"\n'
            f'      sha256: "{digest}"'
        )
    sources_yaml = "\n".join(source_blocks)
    return (
        "schema_version: 1\n"
        "\n"
        "context:\n"
        f'  version: "{version}"\n'
        f'  tag: "{tag}"\n'
        "\n"
        "package:\n"
        "  name: tlc-rs\n"
        '  version: "${{ version }}"\n'
        "\n"
        "source:\n"
        f"{sources_yaml}\n"
        "\n"
        "build:\n"
        "  number: 0\n"
        "  script:\n"
        "    - if: unix\n"
        "      then:\n"
        '        - mkdir -p "$PREFIX/bin"\n'
        '        - install -m 0755 tlc-rs "$PREFIX/bin/tlc-rs"\n'
        "    - if: win\n"
        "      then:\n"
        '        - if not exist "%LIBRARY_BIN%" mkdir "%LIBRARY_BIN%"\n'
        '        - copy /Y tlc-rs.exe "%LIBRARY_BIN%\\tlc-rs.exe"\n'
        "\n"
        "tests:\n"
        "  - script:\n"
        "      - tlc-rs --help-llm general\n"
        "\n"
        "about:\n"
        f'  homepage: "https://github.com/{repo}"\n'
        f'  repository: "https://github.com/{repo}"\n'
        "  license: MIT\n"
        "  license_file:\n"
        "    - LICENSE\n"
        "    - NOTICE\n"
        '  summary: "Unified Rust TLA+ and PlusCal model checker with Cranelift JIT, Metal, exact Reals, and ontology/Lean 4"\n'
        "\n"
        "extra:\n"
        "  recipe-maintainers:\n"
        "    - samuraisatoshi\n"
    )


def render_conda_forge_recipe(
    repo: str,
    tag: str,
    version: str,
    source_sha256: str,
) -> str:
    return (
        "schema_version: 1\n"
        "\n"
        "context:\n"
        f'  version: "{version}"\n'
        f'  tag: "{tag}"\n'
        "\n"
        "package:\n"
        "  name: tlc-rs\n"
        '  version: "${{ version }}"\n'
        "\n"
        "source:\n"
        f'  url: "https://github.com/{repo}/archive/refs/tags/{tag}.tar.gz"\n'
        f'  sha256: "{source_sha256}"\n'
        "\n"
        "build:\n"
        "  number: 0\n"
        "  script:\n"
        "    - if: unix\n"
        "      then:\n"
        '        - cargo-bundle-licenses --format yaml --output THIRDPARTY.yml\n'
        '        - cargo install --no-track --locked --root "$PREFIX" --path tla-cli\n'
        "    - if: win\n"
        "      then:\n"
        '        - cargo-bundle-licenses --format yaml --output THIRDPARTY.yml\n'
        '        - cargo install --no-track --locked --root "%LIBRARY_PREFIX%" --path tla-cli\n'
        "\n"
        "requirements:\n"
        "  build:\n"
        "    - ${{ compiler('rust') }}\n"
        "    - ${{ compiler('c') }}\n"
        "    - ${{ stdlib('c') }}\n"
        "    - cargo-bundle-licenses\n"
        "\n"
        "tests:\n"
        "  - script:\n"
        "      - tlc-rs --help-llm general\n"
        "\n"
        "about:\n"
        f'  homepage: "https://github.com/{repo}"\n'
        f'  repository: "https://github.com/{repo}"\n'
        "  license: MIT\n"
        "  license_file:\n"
        "    - LICENSE\n"
        "    - NOTICE\n"
        "    - THIRDPARTY.yml\n"
        '  summary: "Unified Rust TLA+ and PlusCal model checker with Cranelift JIT, Metal, exact Reals, and ontology/Lean 4"\n'
        "\n"
        "extra:\n"
        "  recipe-maintainers:\n"
        "    - samuraisatoshi\n"
    )


def check_no_symlink(path: pathlib.Path, label: str) -> None:
    if path.is_symlink():
        raise ValueError(f"{label} must not be a symlink: {path}")


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Render Conda v1 (rattler-build) recipes from SHA256SUMS.txt."
    )
    parser.add_argument("--repo", default="samuraisatoshi/tlc-rs")
    parser.add_argument("--tag", required=True)
    parser.add_argument("--sums", required=True)
    parser.add_argument("--out-dir", required=True)
    parser.add_argument("--dist-dir", default=None)
    parser.add_argument("--source-sha256", default=None)
    args = parser.parse_args()

    tag = args.tag.strip()
    repo = args.repo.strip()
    m_tag = TAG_RE.match(tag)
    if not m_tag:
        sys.stderr.write(f"Error: invalid release tag '{args.tag}'\n")
        return 1
    if not REPO_RE.match(repo):
        sys.stderr.write(f"Error: invalid GitHub repository '{args.repo}'\n")
        return 1

    version = m_tag.group(1)
    sums_path = pathlib.Path(args.sums)
    out_dir = pathlib.Path(args.out_dir)
    dist_dir: pathlib.Path | None = None
    source_sha = DEFAULT_SOURCE_SHA_PLACEHOLDER

    try:
        check_no_symlink(out_dir, "output directory")
        if args.dist_dir is not None:
            raw_dist = pathlib.Path(args.dist_dir)
            check_no_symlink(raw_dist, "dist directory")
            if not raw_dist.is_dir():
                raise ValueError(f"dist directory does not exist: {raw_dist}")
            dist_dir = raw_dist.resolve()
        if args.source_sha256 is not None:
            candidate = args.source_sha256.strip().lower()
            if not SHA_RE.match(candidate):
                raise ValueError(f"Invalid --source-sha256 digest: {args.source_sha256}")
            source_sha = candidate

        sums = parse_sums(sums_path)
        binary_yaml = render_binary_recipe(repo, tag, version, sums, dist_dir)
        forge_yaml = render_conda_forge_recipe(repo, tag, version, source_sha)

        binary_dir = out_dir / "binary"
        forge_dir = out_dir / "conda-forge"
        for d in (binary_dir, forge_dir):
            check_no_symlink(d, "recipe directory")
        targets = [
            (binary_dir / "recipe.yaml", binary_yaml),
            (forge_dir / "recipe.yaml", forge_yaml),
        ]
        for path, _ in targets:
            check_no_symlink(path, "output file")
    except ValueError as exc:
        sys.stderr.write(f"Error: {exc}\n")
        return 1

    for path, content in targets:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")

    written = [str(path) for path, _ in targets]
    print(f"[render-recipe] wrote {', '.join(written)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
