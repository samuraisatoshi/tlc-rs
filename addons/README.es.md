# Add-ons Opcionales de `tlc-rs` (`addons/`)

*[English](./README.md) | [Português (BR)](./README.pt-BR.md) | [Français](./README.fr.md)*

Todos los componentes en `addons/` son **100% opcionales y desacoplados** del uso clásico en terminal (`tlc-rs [options] <Spec>`).

| Add-on | Ruta | Descripción |
| :--- | :--- | :--- |
| **Paquetes de Plugins Multi-Host** | [plugins/](./plugins/) y [pack-plugins.sh](./pack-plugins.sh) | Manifiestos listos para **Antigravity**, **Grok Build CLI**, **OpenAI Codex**, **Hermes** y **Cursor**, reutilizando [SKILL.md](../.agents/skills/tlc-rs/SKILL.md). |
| **Contrato de Security Proxy** | [mcp-proxy/README.es.md](./mcp-proxy/README.es.md) | Especificación Zero-Trust `HTTPS / mTLS / OAuth 2.1 <-> STDIO` para **Grok Bot** y pasarelas en la nube con `--tlcrs-mcp-root` y `--tlcrs-mcp-mode`. |
| **Generador Mermaid Statechart** | [statechart/trace-to-mermaid.py](./statechart/trace-to-mermaid.py) | Conversor sin JVM de `tlcrs.trace.v1` JSON o `-dump dot` a diagramas Mermaid `stateDiagram-v2`. |
