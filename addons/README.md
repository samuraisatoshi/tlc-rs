# `tlc-rs` Optional Add-ons (`addons/`)

*[Português (BR)](./README.pt-BR.md) | [Español](./README.es.md) | [Français](./README.fr.md)*

All components in `addons/` are **100% optional and decoupled** from classic standalone terminal execution (`tlc-rs [options] <Spec>`).

| Add-on | Path | Description |
| :--- | :--- | :--- |
| **Multi-Host Plugin Bundles** | [plugins/](./plugins/) & [pack-plugins.sh](./pack-plugins.sh) | Ready-to-install manifests for **Antigravity**, **Grok Build CLI**, **OpenAI Codex**, **Hermes**, and **Cursor**, sharing the single ASD-STE100 skill in [SKILL.md](../.agents/skills/tlc-rs/SKILL.md). |
| **Security Proxy Contract** | [mcp-proxy/README.md](./mcp-proxy/README.md) | Zero-Trust `HTTPS / mTLS / OAuth 2.1 <-> STDIO` specification for **Grok Bot** and cloud gateways using `--tlcrs-mcp-root` and `--tlcrs-mcp-mode`. |
| **Statechart Mermaid Generator** | [statechart/trace-to-mermaid.py](./statechart/trace-to-mermaid.py) | Zero-JVM converter from `tlcrs.trace.v1` JSON or `-dump dot` to `stateDiagram-v2` Mermaid diagrams. |
