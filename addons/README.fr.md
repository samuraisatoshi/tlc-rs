# Add-ons Optionnels de `tlc-rs` (`addons/`)

*[English](./README.md) | [Português (BR)](./README.pt-BR.md) | [Español](./README.es.md)*

Tous les composants sous `addons/` sont **100 % optionnels et découplés** de l'usage terminal classique (`tlc-rs [options] <Spec>`).

| Add-on | Chemin | Description |
| :--- | :--- | :--- |
| **Bundles Plugins Multi-Hôtes** | [plugins/](./plugins/) et [pack-plugins.sh](./pack-plugins.sh) | Manifestes prêts à l'emploi pour **Antigravity**, **Grok Build CLI**, **OpenAI Codex**, **Hermes** et **Cursor**, partageant [SKILL.md](../.agents/skills/tlc-rs/SKILL.md). |
| **Contrat Security Proxy** | [mcp-proxy/README.fr.md](./mcp-proxy/README.fr.md) | Spécification Zero-Trust `HTTPS / mTLS / OAuth 2.1 <-> STDIO` pour **Grok Bot** et passerelles cloud via `--tlcrs-mcp-root` et `--tlcrs-mcp-mode`. |
| **Générateur Mermaid Statechart** | [statechart/trace-to-mermaid.py](./statechart/trace-to-mermaid.py) | Convertisseur sans JVM de `tlcrs.trace.v1` JSON ou `-dump dot` vers des diagrammes Mermaid `stateDiagram-v2`. |
