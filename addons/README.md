# `tlc-rs` Optional Add-ons (`addons/`)

*[Português (BR)](./README.pt-BR.md) | [Español](./README.es.md) | [Français](./README.fr.md)*

All components in `addons/` are **100% optional and decoupled** from classic standalone terminal execution (`tlc-rs [options] <Spec>`).

| Add-on | Path | Description |
| :--- | :--- | :--- |
| **Homebrew Tap & Remote Installer** | [homebrew/README.md](./homebrew/README.md), [install.sh](./install.sh), [tlc-rs-plugin](./tlc-rs-plugin) | Automated installation via `brew tap samuraisatoshi/tap` or `1`-line `curl` installer (`--host <harness>`). |
| **Multi-Host Plugin Templates** | [plugins/](./plugins/) & [build-release-addons.sh](./build-release-addons.sh) | Manifests packaged automatically by GitHub Actions for **Antigravity**, **Grok**, **Codex**, **Hermes**, and **Cursor**. |
| **Security Proxy Contract** | [mcp-proxy/README.md](./mcp-proxy/README.md) | Zero-Trust `HTTPS / mTLS / OAuth 2.1 <-> STDIO` specification for **Grok Bot** and cloud gateways (`--tlcrs-mcp-root`, `--tlcrs-mcp-mode`). |
| **Statechart Mermaid Generator** | [statechart/trace-to-mermaid.py](./statechart/trace-to-mermaid.py) | Zero-JVM converter from `tlcrs.trace.v1` JSON or `-dump dot` to `stateDiagram-v2` Mermaid diagrams (complementing native `tlc-rs --tlcrs-mermaid`). |
| **Plugin Directory & Marketplace Guide** | [marketplace/README.md](./marketplace/README.md) | Submission and `1`-click catalog guide for **Antigravity**, **Claude Code**, **Cursor**, and **OpenAI Codex**. |
