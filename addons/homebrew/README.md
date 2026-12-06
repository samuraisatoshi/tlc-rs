# `tlc-rs` Homebrew Tap & Remote Installation Guide (ASD-STE100)

*[Português (BR)](./README.pt-BR.md) | [Español](./README.es.md) | [Français](./README.fr.md)*

## 1. Architecture Overview

`samuraisatoshi/homebrew-tap` provides two independent formulas on macOS and Linux.  
`tlc-rs` installs only the standalone classic CLI binary.  
`tlc-rs-addons` installs `tlc-rs-plugin`, `tlc-rs-mermaid`, and optional plugin bundles.

## 2. Install with Homebrew (`macOS` and `Linux`)

1. Register the official tap once:
   ```sh
   brew tap samuraisatoshi/tap
   ```
2. Install only the standalone `tlc-rs` binary for classic terminal usage:
   ```sh
   brew install tlc-rs
   ```
3. Install `tlc-rs-addons` when you need AI agent plugins or Mermaid statecharts:
   ```sh
   brew install tlc-rs-addons
   ```
4. Install only the plugins for the harnesses that you use:
   ```sh
   tlc-rs-plugin install antigravity grok codex
   ```
5. Check the active installation status of all supported harnesses:
   ```sh
   tlc-rs-plugin status
   ```
6. Remove any installed harness plugin when you no longer need it:
   ```sh
   tlc-rs-plugin uninstall grok
   ```

## 3. Install without Homebrew (`1-Line Remote Installer`)

| Goal | Command |
| :--- | :--- |
| **Standalone binary only** | `curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh \| sh` |
| **Binary + selected plugins** | `curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh \| sh -s -- --host antigravity,grok` |
| **Binary + all plugins** | `curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh \| sh -s -- --host all` |

## 4. Automated Tap Publishing (`GitHub Actions`)

1. Create an empty public repository named `samuraisatoshi/homebrew-tap` on GitHub.
2. Add a fine-grained token secret named `HOMEBREW_TAP_TOKEN` in `samuraisatoshi/tlc-rs`.
3. Publish a GitHub Release in `samuraisatoshi/tlc-rs`.
4. Verify that `release.yml` updates `Formula/tlc-rs.rb` and `Formula/tlc-rs-addons.rb` automatically.
