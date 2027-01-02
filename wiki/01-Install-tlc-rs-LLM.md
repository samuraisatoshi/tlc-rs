# Chapter 1 — Install `tlc-rs` — LLM Edition (`01-Install-tlc-rs-LLM`)

> **Human Edition**: [`01-Install-tlc-rs`](./01-Install-tlc-rs)

## 1. `5W2H` Execution Header

```text
WHO=llm-agent
WHAT=INSTALL_STANDALONE_TLCRS_BINARY
WHEN=tlc-rs-missing-from-PATH
WHERE=brew-prefix-or-$HOME/.local/bin
WHY=enable-zero-jvm-formal-verification
HOW=homebrew-or-sha256-verified-installer
HOW_MUCH=binaries=1,harness_mutations=0
```

## 2. Deterministic Method Selection Table

| Condition | Execute Exact Command | Output Path |
| :--- | :--- | :--- |
| `command -v brew` exits `0` | `brew tap samuraisatoshi/tap && brew trust samuraisatoshi/tap && brew install tlc-rs` | `$(brew --prefix)/bin/tlc-rs` |
| macOS/Linux without `brew` | `curl --proto '=https' --tlsv1.2 -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh \| sh` | `$HOME/.local/bin/tlc-rs` |
| Specific tag required (`<TAG>`) | `curl --proto '=https' --tlsv1.2 -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/download/<TAG>/install.sh \| sh -s -- --version <TAG>` | `$HOME/.local/bin/tlc-rs` |
| Windows `x86_64` PowerShell | Download `tlc-rs-<TAG>-x86_64-pc-windows-msvc.zip` + verify against `SHA256SUMS.txt` | `%USERPROFILE%\.local\bin\tlc-rs.exe` |
| `command -v cargo-binstall` exits `0` | `cargo binstall --git https://github.com/samuraisatoshi/tlc-rs.git tla-cli` | `$CARGO_HOME/bin/tlc-rs` |
| Conda local channel (`rattler-build`) | `addons/conda/build-channel.sh --tag <TAG> --sums SHA256SUMS.txt --out-channel target/conda-channel` | `target/conda-channel/<subdir>/*.conda` |
| Source build (`cargo` `1.85+`) | `cargo install --git https://github.com/samuraisatoshi/tlc-rs.git tla-cli --locked` | `$CARGO_HOME/bin/tlc-rs` |

## 3. Target Triple Asset Matrix

| `uname -s` | `uname -m` | Release Asset Suffix |
| :--- | :--- | :--- |
| `Darwin` | `arm64` / `aarch64` | `aarch64-apple-darwin.tar.gz` |
| `Darwin` | `x86_64` | `x86_64-apple-darwin.tar.gz` |
| `Linux` | `x86_64` / `amd64` | `x86_64-unknown-linux-gnu.tar.gz` |
| `Linux` | `aarch64` / `arm64` | `aarch64-unknown-linux-gnu.tar.gz` |
| `Windows_NT` | `AMD64` | `x86_64-pc-windows-msvc.zip` |

## 4. Mandatory Agent Rules

1. Run `command -v tlc-rs && tlc-rs --help-llm general >/dev/null` before attempting installation.
2. Do not pass `--host` to `install.sh` when the user requested only the standalone binary.
3. Do not bypass `SHA256SUMS.txt` verification when downloading release tarballs manually.
4. Verify installation success with `tlc-rs -h` (expected exit code `0`).
