# Especificación de Security Proxy de `tlc-rs` (ASD-STE100)

*[English](./README.md) | [Português (BR)](./README.pt-BR.md) | [Français](./README.fr.md)*

## 1. Alcance Arquitectónico

`tlc-rs` abre cero sockets de red y usa cero dependencias externas.  
El Security Proxy aplica `HTTPS`, `mTLS`, `OAuth 2.1`, `RBAC`, cuotas y registros `SIEM`.  
El proxy envía llamadas JSON-RPC `2.0` autorizadas hacia `tlc-rs --tlcrs-mcp` por `STDIO`.  
El modo CLI clásico (`tlc-rs [options] <Spec>`) permanece `100%` intacto ([TlcrsAddonSecurityPolicy.tla](../../examples/08-tlcrs-self-verification/TlcrsAddonSecurityPolicy.tla)).

## 2. Reglas de Confinamiento (`--tlcrs-mcp`)

1. Pase `--tlcrs-mcp-root <ABS_DIR>` al iniciar `tlc-rs` desde el proxy.
2. Pase `--tlcrs-mcp-mode readonly` para bots externos en la nube (como Grok Bot).
3. Pase `--tlcrs-mcp-mode stateless` para pasarelas HTTP sin estado en segundo plano.
4. No permita que clientes remotos modifiquen las banderas CLI de `tlc-rs`.

```sh
tlc-rs --tlcrs-mcp --tlcrs-mcp-root /var/sandbox/job-12345 --tlcrs-mcp-mode readonly
```

| Bandera | Valor | Garantía Demostrada |
| :--- | :--- | :--- |
| `--tlcrs-mcp-root <ABS_DIR>` | Directorio absoluto existente | Bloquea `..`, prefijo `-` y *symlinks* externos (`NoRootEscape`). |
| `--tlcrs-mcp-mode full` | Predeterminado en IDEs locales | Habilita las `5` herramientas MCP. |
| `--tlcrs-mcp-mode stateless` | Pasarelas HTTP efímeras | Deshabilita `async_run`, `home`, `recover_from`, `query` y `control`. |
| `--tlcrs-mcp-mode readonly` | Bots externos / auditoría | Aplica `stateless` y bloquea escrituras PlusCal (`ReadonlyZeroDiskMutation`). |
