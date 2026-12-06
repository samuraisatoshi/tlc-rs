# Especificação de Security Proxy do `tlc-rs` (ASD-STE100)

*[English](./README.md) | [Español](./README.es.md) | [Français](./README.fr.md)*

## 1. Escopo Arquitetural

O `tlc-rs` abre zero sockets de rede e usa zero crates externas.  
O Security Proxy aplica `HTTPS`, `mTLS`, `OAuth 2.1`, `RBAC`, cotas e auditoria `SIEM`.  
O proxy encaminha chamadas JSON-RPC `2.0` autorizadas para `tlc-rs --tlcrs-mcp` via `STDIO`.  
A execução clássica de terminal (`tlc-rs [options] <Spec>`) permanece `100%` inalterada ([TlcrsAddonSecurityPolicy.tla](../../examples/08-tlcrs-self-verification/TlcrsAddonSecurityPolicy.tla)).

## 2. Regras de Confinamento (`--tlcrs-mcp`)

1. Passe `--tlcrs-mcp-root <ABS_DIR>` ao iniciar o `tlc-rs` a partir do proxy.
2. Passe `--tlcrs-mcp-mode readonly` para bots externos (como Grok Bot).
3. Passe `--tlcrs-mcp-mode stateless` para gateways HTTP sem estado em segundo plano.
4. Não permita que clientes remotos alterem os argumentos de linha de comando do `tlc-rs`.

```sh
tlc-rs --tlcrs-mcp --tlcrs-mcp-root /var/sandbox/job-12345 --tlcrs-mcp-mode readonly
```

| Flag | Valor | Garantia Provada em TLA+ |
| :--- | :--- | :--- |
| `--tlcrs-mcp-root <ABS_DIR>` | Diretório absoluto existente | Bloqueia `..`, prefixo `-` e *symlinks* externos (`NoRootEscape`). |
| `--tlcrs-mcp-mode full` | Padrão em IDEs locais | Habilita as `5` ferramentas MCP. |
| `--tlcrs-mcp-mode stateless` | Gateways HTTP efêmeros | Desabilita `async_run`, `home`, `recover_from`, `query` e `control`. |
| `--tlcrs-mcp-mode readonly` | Bots externos / auditoria | Aplica `stateless` e bloqueia gravações PlusCal em disco (`ReadonlyZeroDiskMutation`). |

## 3. Contrato de Transporte

| Camada | Requisito |
| :--- | :--- |
| **Entrada HTTPS** | Aceite `POST /mcp` (`application/json`) sob `TLS 1.3` ou `mTLS` (`<= 4 MiB`). |
| **Autenticação** | Valide `Bearer <JWT>` ou certificado mTLS antes de escrever no `stdin`. |
| **Framing STDIO** | Envie `Content-Length: <N>\r\n\r\n<json>` (ou NDJSON) no `stdin`. Leia a resposta correspondente no `stdout`. |
| **Isolamento de SO** | Execute o `tlc-rs` em container sem rede (`bwrap --unshare-net` ou `nsjail`). |
| **Códigos HTTP** | Retorne `401/403` sem auth, `413` acima de `4 MiB`, `504` em timeout e `200` na resposta. |
