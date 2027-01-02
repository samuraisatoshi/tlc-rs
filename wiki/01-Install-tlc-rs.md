# Chapter 1 — Install `tlc-rs` (Standalone Classic CLI)

> **LLM Edition**: Read [`01-Install-tlc-rs-LLM`](./01-Install-tlc-rs-LLM) for the non-interactive machine installation card.

This chapter installs **only** the standalone `tlc-rs` binary.  
This installation does not touch any AI harness directory (`~/.gemini`, `~/.claude`, `~/.grok`, `~/.codex`, `~/.hermes`, or `~/.cursor`).  
Go to [`02-Install-Addons-By-Harness`](./02-Install-Addons-By-Harness) if you want to install AI harness plugins later.

---

## 1. Choose an Installation Method

| Method | Supported Platforms | Best For |
| :--- | :--- | :--- |
| **Option A: Homebrew Tap** | macOS (`arm64`, `x86_64`), Linux (`x86_64`, `aarch64`) | Automated upgrades with `brew upgrade tlc-rs`. |
| **Option B: 1-Line Remote Installer** | macOS (`arm64`, `x86_64`), Linux (`x86_64`, `aarch64`) | Servers, CI runners, and machines without Homebrew. |
| **Option C: GitHub Release Archive** | macOS, Linux, Windows (`x86_64-pc-windows-msvc`) | Air-gapped hosts and manual SHA-256 verification. |
| **Option D: `cargo-binstall`** | macOS, Linux, Windows (`x86_64-pc-windows-msvc`) | Fast prebuilt binary installs for Rust developers. |
| **Option E: Conda (`rattler-build`)** | macOS, Linux, Windows (`win-64`) | Local or static Conda channels and `conda-forge` recipes. |
| **Option F: Build from Source (`Cargo`)** | Any Rust `1.85+` target | Custom CPU flags and contributor builds. |

---

## 2. Option A — Install via Homebrew (`macOS` and `Linux`)

1. Register the official `samuraisatoshi/tap` repository once:
   ```sh
   brew tap samuraisatoshi/tap
   ```
2. Approve the tap in Homebrew:
   ```sh
   brew trust samuraisatoshi/tap
   ```
3. Install the standalone `tlc-rs` binary:
   ```sh
   brew install tlc-rs
   ```
4. Verify the installed binary and sealed help manifest:
   ```sh
   tlc-rs -h
   ```

---

## 3. Option B — Install via 1-Line Remote Script (`SHA-256` Verified)

The remote installer downloads `SHA256SUMS.txt` over TLS 1.2+ and verifies the archive digest before extraction.

1. Install `tlc-rs` into `$HOME/.local/bin`:
   ```sh
   curl --proto '=https' --tlsv1.2 -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh | sh
   ```
2. Add `$HOME/.local/bin` to your shell `PATH` if that directory is not yet listed:
   ```sh
   export PATH="$HOME/.local/bin:$PATH"
   ```
3. Pin a specific release tag or installation prefix when required:
   ```sh
   curl --proto '=https' --tlsv1.2 -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/download/v0.1.0/install.sh | sh -s -- --version v0.1.0 --prefix "$HOME/.local"
   ```

---

## 4. Option C — Install from GitHub Release Archive (`macOS`, `Linux`, `Windows`)

1. Download the archive for your target triple and `SHA256SUMS.txt` from [GitHub Releases](https://github.com/samuraisatoshi/tlc-rs/releases/latest).
2. Verify the archive checksum before extraction:
   ```sh
   shasum -a 256 --ignore-missing -c SHA256SUMS.txt
   ```
3. Extract the binary and place `tlc-rs` (or `tlc-rs.exe` on Windows) into a directory on your `PATH`.

| OS / Architecture | Release Asset Pattern |
| :--- | :--- |
| macOS Apple Silicon | `tlc-rs-v<VERSION>-aarch64-apple-darwin.tar.gz` |
| macOS Intel | `tlc-rs-v<VERSION>-x86_64-apple-darwin.tar.gz` |
| Linux `x86_64` | `tlc-rs-v<VERSION>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux `ARM64` | `tlc-rs-v<VERSION>-aarch64-unknown-linux-gnu.tar.gz` |
| Windows `x86_64` | `tlc-rs-v<VERSION>-x86_64-pc-windows-msvc.zip` |

---

## 5. Option D — Install via `cargo-binstall` (`macOS`, `Linux`, `Windows`)

1. Install `tlc-rs` from GitHub Release archives using `cargo-binstall`:
   ```sh
   cargo binstall --git https://github.com/samuraisatoshi/tlc-rs.git tla-cli
   ```
2. Verify the installed binary:
   ```sh
   tlc-rs -h
   ```

---

## 6. Option E — Package and Install via Conda (`conda`, `mamba`, `pixi`)

`addons/conda/` provides `rattler-build` v1 recipes and a static channel builder.  
It reuses the five prebuilt GitHub Release binaries.  
A `conda-forge` submission recipe is also generated from `addons/conda/render-recipe.py`.  
`conda install -c conda-forge tlc-rs` is not active yet.

1. Download `SHA256SUMS.txt` from the GitHub Release for your tag.
2. Build a local Conda channel with `addons/conda/build-channel.sh`:
   ```sh
   addons/conda/build-channel.sh --tag v0.10.1 --sums SHA256SUMS.txt --out-channel target/conda-channel
   ```
3. Install from the local or hosted static channel:
   ```sh
   conda install --override-channels -c file:///path/to/conda-channel tlc-rs
   ```

---

## 7. Option F — Build from Source (`Rust 1.85+`, Zero External Crates)

1. Clone the official repository:
   ```sh
   git clone https://github.com/samuraisatoshi/tlc-rs.git
   ```
2. Build and install the `tla-cli` binary crate:
   ```sh
   cargo install --path tlc-rs/tla-cli --locked
   ```

---

## 8. Post-Install Verification and Uninstall

1. Confirm that `tlc-rs` responds cleanly:
   ```sh
   tlc-rs -h
   ```
2. Remove `tlc-rs` via Homebrew if you installed Option A:
   ```sh
   brew uninstall tlc-rs
   ```
3. Delete `$HOME/.local/bin/tlc-rs` if you installed Option B.
