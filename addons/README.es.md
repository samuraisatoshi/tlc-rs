# Add-ons Opcionales de `tlc-rs` (`addons/`)

*[English](./README.md) | [Português (BR)](./README.pt-BR.md) | [Français](./README.fr.md)*

Todos los componentes en `addons/` son **100% opcionales y desacoplados** del uso clásico en terminal (`tlc-rs [options] <Spec>`).

| Add-on | Ruta | Descripción |
| :--- | :--- | :--- |
| **Homebrew Tap e Instalador Remoto** | [homebrew/README.es.md](./homebrew/README.es.md), [install.sh](./install.sh), [tlc-rs-plugin](./tlc-rs-plugin) | Instalación automática mediante `brew tap samuraisatoshi/tap` o `install.sh` en `1` línea (`--host <harness>`). |
| **Plantillas de Plugins Multi-Host** | [plugins/](./plugins/) y [build-release-addons.sh](./build-release-addons.sh) | Manifiestos empaquetados en GitHub Actions para **Antigravity**, **Grok**, **Codex**, **Hermes** y **Cursor**. |
| **Contrato de Security Proxy** | [mcp-proxy/README.es.md](./mcp-proxy/README.es.md) | Especificación Zero-Trust `HTTPS / mTLS / OAuth 2.1 <-> STDIO` para **Grok Bot** y pasarelas cloud (`--tlcrs-mcp-root`, `--tlcrs-mcp-mode`). |
| **Generador Mermaid Statechart** | [statechart/trace-to-mermaid.py](./statechart/trace-to-mermaid.py) | Conversor sin JVM de `tlcrs.trace.v1` JSON o `-dump dot` a Mermaid `stateDiagram-v2` (complementario al nativo `tlc-rs --tlcrs-mermaid`). |
| **Guía de Directorios y Marketplaces** | [marketplace/README.es.md](./marketplace/README.es.md) | Guía de publicación en **Antigravity**, **Claude Code**, **Cursor** y **OpenAI Codex**. |
