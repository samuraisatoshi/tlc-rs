# `tlc-rs` Security Proxy Specification (ASD-STE100)

*[Português (BR)](./README.pt-BR.md) | [Español](./README.es.md) | [Français](./README.fr.md)*

## 1. Architecture Scope

`tlc-rs` opens zero network sockets and uses zero external crates.  
Your Security Proxy handles `HTTPS`, `mTLS`, `OAuth 2.1`, `RBAC`, rate limits, and `SIEM` logs.  
The proxy forwards authorized JSON-RPC `2.0` calls to `tlc-rs --tlcrs-mcp` over `STDIO`.  
Classic terminal execution (`tlc-rs [options] <Spec>`) stays `100%` unchanged ([TlcrsAddonSecurityPolicy.tla](../../examples/08-tlcrs-self-verification/TlcrsAddonSecurityPolicy.tla)).

## 2. Process Confinement Rules (`--tlcrs-mcp` Only)

1. Pass `--tlcrs-mcp-root <ABS_DIR>` when starting `tlc-rs` from a remote proxy.
2. Pass `--tlcrs-mcp-mode readonly` for untrusted cloud bots (such as Grok Bot).
3. Pass `--tlcrs-mcp-mode stateless` when each HTTP call must run without background state.
4. Do not allow remote clients to set command-line flags on `tlc-rs`.

```sh
tlc-rs --tlcrs-mcp --tlcrs-mcp-root /var/sandbox/job-12345 --tlcrs-mcp-mode readonly
```

| Flag | Values | Verified Guarantee |
| :--- | :--- | :--- |
| `--tlcrs-mcp-root <ABS_DIR>` | Existing absolute directory | Blocks `..`, leading `-` segments, and external symlinks (`NoRootEscape`). |
| `--tlcrs-mcp-mode full` | Default for local IDEs | Enables all `5` MCP tools. |
| `--tlcrs-mcp-mode stateless` | Ephemeral HTTP gateways | Disables `async_run`, `home`, `recover_from`, `query`, and `control`. |
| `--tlcrs-mcp-mode readonly` | External / audit bots | Applies `stateless` and blocks PlusCal disk writes (`ReadonlyZeroDiskMutation`). |

## 3. Gateway Transport Contract

| Layer | Requirement |
| :--- | :--- |
| **Inbound HTTPS** | Accept `POST /mcp` (`application/json`) over `TLS 1.3` or `mTLS` (`<= 4 MiB`). |
| **Authentication** | Validate `Bearer <JWT>` or mTLS certificates before writing to `stdin`. |
| **STDIO Framing** | Write `Content-Length: <N>\r\n\r\n<json>` (or single-line NDJSON) to `stdin`. Read the reply frame from `stdout`. |
| **OS Isolation** | Run `tlc-rs` inside a network-isolated container (`bwrap --unshare-net` or `nsjail`). |
| **HTTP Statuses** | Return `401/403` on auth failure, `413` on size overflow, `504` on timeout, `200` on reply. |
