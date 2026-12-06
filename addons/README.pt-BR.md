# Add-ons Opcionais do `tlc-rs` (`addons/`)

*[English](./README.md) | [Español](./README.es.md) | [Français](./README.fr.md)*

Todos os itens em `addons/` são **100% opcionais e desacoplados** da execução standalone clássica de terminal (`tlc-rs [options] <Spec>`).

| Add-on | Caminho | Descrição |
| :--- | :--- | :--- |
| **Pacotes de Plugins Multi-Host** | [plugins/](./plugins/) e [pack-plugins.sh](./pack-plugins.sh) | Manifestos prontos para **Antigravity**, **Grok Build CLI**, **OpenAI Codex**, **Hermes** e **Cursor**, reutilizando a fonte única ASD-STE100 em [SKILL.md](../.agents/skills/tlc-rs/SKILL.md). |
| **Contrato de Security Proxy** | [mcp-proxy/README.pt-BR.md](./mcp-proxy/README.pt-BR.md) | Especificação Zero-Trust `HTTPS / mTLS / OAuth 2.1 <-> STDIO` para **Grok Bot** e gateways em nuvem via `--tlcrs-mcp-root` e `--tlcrs-mcp-mode`. |
| **Gerador Mermaid Statechart** | [statechart/trace-to-mermaid.py](./statechart/trace-to-mermaid.py) | Conversor sem JVM de `tlcrs.trace.v1` JSON ou `-dump dot` para diagramas Mermaid `stateDiagram-v2`. |
