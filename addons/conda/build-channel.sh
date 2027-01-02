#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="samuraisatoshi/tlc-rs"
TAG=""
SUMS=""
OUT_CHANNEL=""
DIST_DIR=""
PLATFORMS="osx-arm64,osx-64,linux-64,linux-aarch64,win-64"
SKIP_TESTS=0

usage() {
  echo "usage: $0 --tag <TAG> --sums <SHA256SUMS.txt> --out-channel <DIR> [--repo <OWNER/REPO>] [--dist-dir <DIR>] [--platforms <CSV>] [--skip-tests]" >&2
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --repo)
      REPO="$2"
      shift 2
      ;;
    --tag)
      TAG="$2"
      shift 2
      ;;
    --sums)
      SUMS="$2"
      shift 2
      ;;
    --out-channel)
      OUT_CHANNEL="$2"
      shift 2
      ;;
    --dist-dir)
      DIST_DIR="$2"
      shift 2
      ;;
    --platforms)
      PLATFORMS="$2"
      shift 2
      ;;
    --skip-tests)
      SKIP_TESTS=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Error: unknown argument '$1'" >&2
      usage
      exit 2
      ;;
  esac
done

if [[ -z "$TAG" || -z "$SUMS" || -z "$OUT_CHANNEL" ]]; then
  usage
  exit 2
fi

RATTLER_BIN=""
if command -v rattler-build >/dev/null 2>&1; then
  RATTLER_BIN="$(command -v rattler-build)"
elif [[ -x "$HOME/.local/bin/rattler-build" ]]; then
  RATTLER_BIN="$HOME/.local/bin/rattler-build"
else
  echo "Error: rattler-build not found in PATH or \$HOME/.local/bin" >&2
  exit 1
fi

detect_host_platform() {
  local os_name arch_name
  os_name="$(uname -s)"
  arch_name="$(uname -m)"
  case "${os_name}:${arch_name}" in
    Darwin:arm64|Darwin:aarch64) echo "osx-arm64" ;;
    Darwin:x86_64) echo "osx-64" ;;
    Linux:x86_64|Linux:amd64) echo "linux-64" ;;
    Linux:aarch64|Linux:arm64) echo "linux-aarch64" ;;
    MINGW*:x86_64|MSYS*:x86_64|CYGWIN*:x86_64) echo "win-64" ;;
    *) echo "unknown" ;;
  esac
}

HOST_PLATFORM="$(detect_host_platform)"
TMP_RECIPES="$(mktemp -d "${TMPDIR:-/tmp}/tlcrs-conda-recipes.XXXXXX")"
cleanup() {
  rm -rf -- "$TMP_RECIPES"
}
trap cleanup EXIT

RENDER_ARGS=(
  python3 "$SCRIPT_DIR/render-recipe.py"
  --repo "$REPO"
  --tag "$TAG"
  --sums "$SUMS"
  --out-dir "$TMP_RECIPES"
)
if [[ -n "$DIST_DIR" ]]; then
  RENDER_ARGS+=(--dist-dir "$DIST_DIR")
fi
"${RENDER_ARGS[@]}"

mkdir -p "$OUT_CHANNEL"

IFS=',' read -r -a PLATFORM_LIST <<< "$PLATFORMS"
for PLAT in "${PLATFORM_LIST[@]}"; do
  PLAT="${PLAT//[[:space:]]/}"
  if [[ -z "$PLAT" ]]; then
    continue
  fi
  BUILD_ARGS=(
    "$RATTLER_BIN" build
    --recipe "$TMP_RECIPES/binary/recipe.yaml"
    --target-platform "$PLAT"
    --output-dir "$OUT_CHANNEL"
  )
  if [[ "$SKIP_TESTS" -eq 1 || "$PLAT" != "$HOST_PLATFORM" ]]; then
    BUILD_ARGS+=(--test skip)
  fi
  echo "[build-channel] building ${PLAT} (host=${HOST_PLATFORM})"
  "${BUILD_ARGS[@]}"
done

echo "[build-channel] channel ready at ${OUT_CHANNEL}"
