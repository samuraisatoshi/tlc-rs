# Guia de Homebrew Tap e Instalação Remota do `tlc-rs` (ASD-STE100)

*[English](./README.md) | [Español](./README.es.md) | [Français](./README.fr.md)*

## 1. Visão Geral

O repositório `samuraisatoshi/homebrew-tap` fornece a fórmula unificada `tlc-rs` e a fórmula opcional `tlc-rs-addons` para macOS e Linux.  
A fórmula `tlc-rs` instala o binário unificado com JIT Cranelift, GPU Metal opcional em Apple Silicon, `Reals` exato (`3B`) e ontologia/Lean 4 (`3C`).  
A fórmula `tlc-rs-jit` permanece como alias transitório obsoleto apontando para `tlc-rs`.  
A fórmula `tlc-rs-addons` instala `tlc-rs-plugin`, `tlc-rs-mermaid` e os pacotes opcionais de plugins.

## 2. Instalação via Homebrew (`macOS` e `Linux`)

1. Registre o tap oficial na máquina:
   ```sh
   brew tap samuraisatoshi/tap
   brew trust samuraisatoshi/tap
   ```
2. Instale o binário unificado `tlc-rs`:
   ```sh
   brew install tlc-rs
   ```
3. Instale `tlc-rs-addons` quando precisar de plugins de agentes ou diagramas Mermaid:
   ```sh
   brew install tlc-rs-addons
   ```
4. Ative somente os plugins dos *harnesses* escolhidos por você:
   ```sh
   tlc-rs-plugin install antigravity grok codex
   ```
5. Consulte o status de instalação de todos os *harnesses* suportados:
   ```sh
   tlc-rs-plugin status
   ```
6. Remova qualquer plugin instalado quando não precisar mais dele:
   ```sh
   tlc-rs-plugin uninstall grok
   ```

## 3. Instalação Remota sem Homebrew (`1 Linha`)

| Objetivo | Comando |
| :--- | :--- |
| **Binário unificado `tlc-rs`** | `curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh \| sh` |
| **Binário + plugins escolhidos** | `curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh \| sh -s -- --host antigravity,grok` |
| **Binário + todos os plugins** | `curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh \| sh -s -- --host all` |

## 4. Governança com `main` Protegida e Publicação Automática

1. Crie o repositório público `samuraisatoshi/homebrew-tap` no GitHub.
2. Ative a proteção da `main` e os controles de segurança com `./addons/homebrew/enable-tap-protection.sh samuraisatoshi/homebrew-tap`.
3. Abra o Pull Request inicial de governança (`ci.yml`, `CODEOWNERS`, `SECURITY.md`) com `./addons/homebrew/open-governance-pr.sh samuraisatoshi/homebrew-tap`.
4. Cadastre o segredo `HOMEBREW_TAP_TOKEN` (`Contents: Read/Write` e `Pull requests: Read/Write`) em `samuraisatoshi/tlc-rs`.
5. Publique uma Release em `samuraisatoshi/tlc-rs` para abrir e integrar via Auto-Merge o Pull Request das fórmulas.
