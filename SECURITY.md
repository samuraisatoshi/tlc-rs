# Security Policy

## Supported Versions

| Version | Supported |
|---|---|
| `v0.4.x` (`main`) | Yes |
| `< v0.4.0` | No |

---

## Security Scope

`tlc-rs` treats the following classes of defects as security or soundness vulnerabilities:

1. **Verification Soundness Defects**: Cases where `tlc-rs` emits a false `No error` verdict instead of matching `tla2tools.jar` (`tla-cli/src/refusal.rs:10`).
2. **Memory Safety Defects**: Undefined behavior or data races in `unsafe` blocks (`obsidian-vault/04-Operations/SECURITY-POSTURE.md`).
3. **Resource-Limit Escapes**: Bypasses of `--tlcrs-max-memory`, `--tlcrs-max-time`, `--tlcrs-max-output`, or `--tlcrs-max-disk`.
4. **Integrity Seal Bypasses**: Bypasses of SHA-256 verification in `tla-seal`.

---

## Reporting a Vulnerability

Do **not** open a public GitHub issue for security or soundness vulnerabilities.

1. Open the repository **Security** tab on GitHub and click **Report a vulnerability** (GitHub Private Vulnerability Reporting).
2. Provide the exact CLI command, minimal `.tla` and `.cfg` inputs, `tlc-rs --version` / commit SHA, and observed output.
3. `@samuraisatoshi` reviews private reports, reproduces the defect against `tla2tools.jar`, and publishes a fix via pull request.
