# Add-ons Optionnels de `tlc-rs` (`addons/`)

*[English](./README.md) | [Português (BR)](./README.pt-BR.md) | [Español](./README.es.md)*

Tous les composants sous `addons/` sont **100 % optionnels et découplés** de l'usage terminal classique (`tlc-rs [options] <Spec>`).

| Add-on | Chemin | Description |
| :--- | :--- | :--- |
| **Homebrew Tap & Installateur Distant** | [homebrew/README.fr.md](./homebrew/README.fr.md), [install.sh](./install.sh), [tlc-rs-plugin](./tlc-rs-plugin) | Installation automatique via `brew tap samuraisatoshi/tap` ou `install.sh` en `1` ligne (`--host <harness>`). |
| **Modèles Plugins Multi-Hôtes** | [plugins/](./plugins/) et [build-release-addons.sh](./build-release-addons.sh) | Manifestes empaquetés dans GitHub Actions pour **Antigravity**, **Grok**, **Codex**, **Hermes** et **Cursor**. |
| **Contrat Security Proxy** | [mcp-proxy/README.fr.md](./mcp-proxy/README.fr.md) | Spécification Zero-Trust `HTTPS / mTLS / OAuth 2.1 <-> STDIO` pour **Grok Bot** et passerelles cloud (`--tlcrs-mcp-root`, `--tlcrs-mcp-mode`). |
| **Générateur Mermaid Statechart** | [statechart/trace-to-mermaid.py](./statechart/trace-to-mermaid.py) | Convertisseur sans JVM de `tlcrs.trace.v1` JSON ou `-dump dot` vers Mermaid `stateDiagram-v2` (complémentaire au natif `tlc-rs --tlcrs-mermaid`). |
| **Guide Annuaires & Marketplaces** | [marketplace/README.fr.md](./marketplace/README.fr.md) | Guide de soumission pour **Antigravity**, **Claude Code**, **Cursor** et **OpenAI Codex**. |
