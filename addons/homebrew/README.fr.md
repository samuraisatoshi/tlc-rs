# Guide Homebrew Tap et Installation Distante de `tlc-rs` (ASD-STE100)

*[English](./README.md) | [Português (BR)](./README.pt-BR.md) | [Español](./README.es.md)*

## 1. Vue d'Ensemble

Le dépôt `samuraisatoshi/homebrew-tap` propose la formule unifiée `tlc-rs` et la formule optionnelle `tlc-rs-addons` sur macOS et Linux.  
`tlc-rs` installe le binaire unifié avec JIT Cranelift, GPU Metal optionnel sur Apple Silicon, `Reals` exacts (`3B`) et ontologie/Lean 4 (`3C`).  
`tlc-rs-jit` reste un alias de transition obsolète pointant vers `tlc-rs`.  
`tlc-rs-addons` installe `tlc-rs-plugin`, `tlc-rs-mermaid` et les bundles de plugins optionnels.

## 2. Installation via Homebrew (`macOS` et `Linux`)

1. Ajoutez le tap officiel une seule fois :
   ```sh
   brew tap samuraisatoshi/tap
   brew trust samuraisatoshi/tap
   ```
2. Installez le binaire unifié `tlc-rs` :
   ```sh
   brew install tlc-rs
   ```
3. Installez `tlc-rs-addons` pour disposer des plugins agents et des diagrammes Mermaid :
   ```sh
   brew install tlc-rs-addons
   ```
4. Activez uniquement les plugins des *harnesses* choisis :
   ```sh
   tlc-rs-plugin install antigravity grok codex
   ```
5. Vérifiez l'état actif de tous les *harnesses* pris en charge :
   ```sh
   tlc-rs-plugin status
   ```
6. Désinstallez tout plugin lorsque vous n'en avez plus besoin :
   ```sh
   tlc-rs-plugin uninstall grok
   ```

## 3. Installation Distante sans Homebrew (`1 Ligne`)

| Objectif | Commande |
| :--- | :--- |
| **Binaire unifié `tlc-rs`** | `curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh \| sh` |
| **Binaire + plugins choisis** | `curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh \| sh -s -- --host antigravity,grok` |
| **Binaire + tous les plugins** | `curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh \| sh -s -- --host all` |

## 4. Gouvernance avec `main` Protégée et Publication Automatique

1. Créez le dépôt public `samuraisatoshi/homebrew-tap` sur GitHub.
2. Activez la protection de `main` avec `./addons/homebrew/enable-tap-protection.sh samuraisatoshi/homebrew-tap`.
3. Ouvrez la Pull Request initiale de gouvernance avec `./addons/homebrew/open-governance-pr.sh samuraisatoshi/homebrew-tap`.
4. Ajoutez le secret `HOMEBREW_TAP_TOKEN` (`Contents: Read/Write` et `Pull requests: Read/Write`) dans `samuraisatoshi/tlc-rs`.
