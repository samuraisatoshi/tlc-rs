# Add-ons Opcionais do `tlc-rs` (`addons/`)

*[English](./README.md) | [Español](./README.es.md) | [Français](./README.fr.md)*

Todos os itens em `addons/` são **100% opcionais e desacoplados** da execução standalone clássica de terminal (`tlc-rs [options] <Spec>`).

| Add-on | Caminho | Descrição |
| :--- | :--- | :--- |
| **Homebrew Tap & Instalador Remoto** | [homebrew/README.pt-BR.md](./homebrew/README.pt-BR.md), [install.sh](./install.sh), [tlc-rs-plugin](./tlc-rs-plugin) | Instalação automática via `brew tap samuraisatoshi/tap` ou instalador remoto de `1` linha (`--host <harness>`). |
| **Templates de Plugins Multi-Host** | [plugins/](./plugins/) e [build-release-addons.sh](./build-release-addons.sh) | Manifestos empacotados automaticamente no GitHub Actions para **Antigravity**, **Grok**, **Codex**, **Hermes** e **Cursor**. |
| **Contrato de Security Proxy** | [mcp-proxy/README.pt-BR.md](./mcp-proxy/README.pt-BR.md) | Especificação Zero-Trust `HTTPS / mTLS / OAuth 2.1 <-> STDIO` para **Grok Bot** e gateways em nuvem (`--tlcrs-mcp-root`, `--tlcrs-mcp-mode`). |
| **Gerador Mermaid Statechart** | [statechart/trace-to-mermaid.py](./statechart/trace-to-mermaid.py) | Conversor sem JVM de `tlcrs.trace.v1` JSON ou `-dump dot` para Mermaid `stateDiagram-v2` (complementar ao nativo `tlc-rs --tlcrs-mermaid`). |
| **Guia de Vitrines e Marketplaces** | [marketplace/README.pt-BR.md](./marketplace/README.pt-BR.md) | Guia de submissão e instalação visual para **Antigravity**, **Claude Code**, **Cursor** e **OpenAI Codex**. |
