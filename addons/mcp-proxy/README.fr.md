# Spécification Security Proxy de `tlc-rs` (ASD-STE100)

*[English](./README.md) | [Português (BR)](./README.pt-BR.md) | [Español](./README.es.md)*

## 1. Périmètre Architectural

`tlc-rs` ouvre zéro socket réseau et utilise zéro crate externe.  
Le Security Proxy applique `HTTPS`, `mTLS`, `OAuth 2.1`, `RBAC`, quotas et journaux `SIEM`.  
Le proxy transmet les appels JSON-RPC `2.0` autorisés vers `tlc-rs --tlcrs-mcp` via `STDIO`.  
L'exécution CLI classique (`tlc-rs [options] <Spec>`) reste `100 %` intacte ([TlcrsAddonSecurityPolicy.tla](../../examples/08-tlcrs-self-verification/TlcrsAddonSecurityPolicy.tla)).

## 2. Règles de Confinement (`--tlcrs-mcp`)

1. Passez `--tlcrs-mcp-root <ABS_DIR>` lors du lancement de `tlc-rs` par le proxy.
2. Passez `--tlcrs-mcp-mode readonly` pour les bots cloud externes (comme Grok Bot).
3. Passez `--tlcrs-mcp-mode stateless` pour les passerelles HTTP sans état persistant.
4. Ne laissez pas les clients distants modifier les options CLI de `tlc-rs`.

```sh
tlc-rs --tlcrs-mcp --tlcrs-mcp-root /var/sandbox/job-12345 --tlcrs-mcp-mode readonly
```

| Option | Valeur | Garantie Prouvée |
| :--- | :--- | :--- |
| `--tlcrs-mcp-root <ABS_DIR>` | Répertoire absolu existant | Bloque `..`, le préfixe `-` et les liens externes (`NoRootEscape`). |
| `--tlcrs-mcp-mode full` | Défaut pour IDE locaux | Active les `5` outils MCP. |
| `--tlcrs-mcp-mode stateless` | Passerelles HTTP éphémères | Désactive `async_run`, `home`, `recover_from`, `query` et `control`. |
| `--tlcrs-mcp-mode readonly` | Bots externes / audit | Applique `stateless` et bloque toute écriture PlusCal (`ReadonlyZeroDiskMutation`). |
