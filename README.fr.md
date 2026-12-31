# tlc-rs

Langues : [EN-US](README.md) | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | **FR**

`tlc-rs` est un vérificateur de modèles en Rust unifié et sans JVM pour **TLA+** et **PlusCal** (`0` crate externe dans les crates domaine `tla-intern`..`tla-pcal` et `xtask`).  
Depuis `v0.9.0`, un seul binaire `tlc-rs` active `Auto` (`flat-jit`), `--tlcrs-ext`, `--tlcrs-check-machine-closure` et `--tlcrs-audit=warn` par défaut sans option.  
Passez `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` avec `TLCRS_ENGINE=interp` pour préserver `100%` la parité classique avec **Java TLC `1.8.0`** (`rev 8650790`).  
Il inclut **`10 / 10` capacités Beyond-TLC** et un serveur MCP STDIO natif de `7` outils.

---

## Démarrage Rapide

Installez le binaire unifié sur macOS ou Linux :

```sh
# Homebrew Tap
brew tap samuraisatoshi/tap && brew install tlc-rs

# Installateur vérifié par SHA-256
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh | sh
```

Téléchargez les archives précompilées et `SHA256SUMS.txt` depuis [GitHub Releases](https://github.com/samuraisatoshi/tlc-rs/releases/latest).

Vérifiez une spécification en trois commandes :

```sh
# 1. Analyse statique de syntaxe et .cfg (< 5 ms)
tlc-rs --tlcrs-sany -config MySpec.cfg MySpec.tla

# 2. Vérification unifiée exhaustive (Auto flat-jit + Beyond-TLC + alerte d'audit)
tlc-rs -workers auto -coverage 1 --tlcrs-mermaid=trace.mmd -config MySpec.cfg MySpec.tla

# 3. Porte CI stricte ou parité classique Java TLC 1.8.0
tlc-rs --tlcrs-audit-strict --tlcrs-llm -config MySpec.cfg MySpec.tla
TLCRS_ENGINE=interp tlc-rs --tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off -config MySpec.cfg MySpec.tla
```

Consultez [`wiki/01-Install-tlc-rs.md`](wiki/01-Install-tlc-rs.md) pour la vérification manuelle et [`wiki/04-Quick-Guide.md`](wiki/04-Quick-Guide.md) pour les options et codes de sortie.

---

## Au-delà de Java TLC `1.8.0` (`10 / 10` Capacités Auparavant Absentes)

Le binaire unifié `tlc-rs v0.10.0` active les volets `1A`–`3B` par défaut sans option. Passez `=off` pour la parité classique `TLC 1.8.0`.

| Volet | Capacité | Java TLC `1.8.0` (Avant) | `tlc-rs v0.10.0` Défaut / Option | Problème Résolu |
| :---: | :--- | :--- | :--- | :--- |
| `1A` | Réordonnancement def-use des conjonctions | `exit 75` (rejette `x'` non assigné) | Défaut ON (`exit 0`) | Écrire des formules naturelles sans réordonner les lignes. |
| `1B` | Vérificateur de machine-closure d'équité | `exit 0` (aucun contrôle) | Défaut ON (`exit 13`) | Détecter les preuves de vivacité faussement vertes. |
| `1C` | Équations temporelles d'actions (`<><<A>>_v`, `P => [][A]_v`) | `exit 255` (forme rejetée) | Défaut ON (`exit 0`) | Valider les jalons SLA et verrous de phase. |
| `2A` | While-plus assume-guarantee (`-+->`) | `exit 255` (rejette `-+->`) | Défaut ON (`exit 0` / `13`) | Vérifier les contrats compositionnels de services. |
| `2B` | Composition d'actions (`\cdot`) et `ENABLED Next^+` | `exit 75` (rejette `\cdot`) | Défaut ON (`exit 0`) | Modéliser des sagas multi-étapes et macro-transitions. |
| `2C` | Vivacité sound sous `SYMMETRY` et `OrdinalSymmetry` | `exit 0` (alerte `2279` non sûre) | Défaut ON (`exit 13`, `0` alerte) | Détecter la famine en cluster sans désactiver la symétrie. |
| `2D` | Compactage discret exact de domaines | Référence (sans compactage creux) | Automatique (`tla-layout` + `jit/`) | Gain de `1.99x–2.73x` avec empreintes identiques. |
| `2E` | Auditeur statique pré-preuve | `exit 0` (aucun audit) | Défaut `warn` / `--tlcrs-audit-strict` (`exit 5`, `proof=no`) | Repérer `Inv == TRUE`, variables orphelines et specs faibles. |
| `3A` | Témoins temporels `\EE` de raffinement | `exit 255` (rejette `\EE`) | Défaut ON (`exit 0` / `13`) | Prouver que `TwoPhase` implémente `TCommit` via CDCL natif. |
| `3B` | Rationnels exacts `Reals` jusqu'à `10^96` | `exit 75` (rejette `/` dans `Reals`) | Défaut ON (`exit 0`) | Journaux financiers et taxes sans erreur d'arrondi. |
| `3C` | Alignement d'ontologie et export Lean 4 | `exit 0` (aucun export) | `tlc-rs --tlcrs-ontology` (`exit 0` / `6`, `proof=no`) | Détecter la dérive des termes et générer des squelettes Lean 4. |

Lisez [`wiki/10-Beyond-TLC-Practical-Guide.md`](wiki/10-Beyond-TLC-Practical-Guide.md) pour des exemples d'ingénierie et modes de défaillance.  
Lisez [`BEYOND-TLC-SCORECARD.md`](obsidian-vault/02-Verification/BEYOND-TLC-SCORECARD.md) pour les limites déclarées et commandes de reproduction.

---

## Parité Classique et Métriques Vérifiées (`TLC 1.8.0`)

Mesuré face à **Java TLC `1.8.0`** sur `tlaplus/Examples` et des modèles creux (Apple M5, `0` divergence sémantique) :

| Campagne | Périmètre | Résultat vs Java TLC `1.8.0` | Rapport |
| :--- | :--- | :--- | :--- |
| **Binaire Unifié (`v0.9.0`)** | `245` specs officielles (`-workers 1`, limite `60s`, `jobs=4`) | **`0` verdict erroné / `0` compte erroné**. Classique (`=off`) : `244/245`, `1.50x` agg / `9.91x` méd (`284.55s` vs `427.52s`). Unifié (zéro option) : `240/245`, `1.07x` agg / `8.88x` méd (`400.14s`). | [`V090-UNIFIED-SINGLE-BINARY-BENCHMARK.md`](obsidian-vault/03-Performance/V090-UNIFIED-SINGLE-BINARY-BENCHMARK.md) |
| **Corpus Officiel Complet (`v0.5.0`)** | `124` modèles non nuls (`-workers 1`, limite `20s`) | `tlc-rs` : `2.36x` agrégé / `24.67x` médian (`84.08s` vs `198.19s`). Sous-ensemble Lamport (`45/45`) : `5.97x` agrégé. | [`V050-OFFICIAL-EXAMPLES-BENCHMARK.md`](obsidian-vault/03-Performance/V050-OFFICIAL-EXAMPLES-BENCHMARK.md) |
| **Suite Lourde Officielle (`v0.5.0`)** | `18` modèles terminés (`-workers 4`) | `flat-jit` : `2.18x` agrégé / `6.47x` médian (`22.99x` sur `7` modèles `flat-jit`). Peak RSS médian : `117.4 MiB` (**`25.6x` moins**) vs `229.7 MiB` (`flat-jit`, `13.1x` moins) vs `3,001.9 MiB` (`TLC 1.8.0`). | [`V050-OFFICIAL-EXAMPLES-BENCHMARK.md`](obsidian-vault/03-Performance/V050-OFFICIAL-EXAMPLES-BENCHMARK.md) |
| **Compactage Wave `2D`** | `SparseEpochNet` et `SparsePortRouter` (`-workers 1`) | `1.99x–2.02x` (`flat-interp`) et `2.06x–2.73x` (`flat-jit`) vs `interp`, avec `0` fallback et comptes identiques. | [`V070-DISCRETE-COMPACTION-BENCH.md`](obsidian-vault/03-Performance/V070-DISCRETE-COMPACTION-BENCH.md) |

Consultez [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) et [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) pour les règles et exclusions.

---

## Binaire de Release (`v0.10.0` Unifié)

Un seul binaire `tlc-rs` embarque les adaptateurs vérifiés tandis que les crates domaine restent à `0` dépendance externe :

| Couche | Crates | Dépendances | Rôle |
| :--- | :--- | :---: | :--- |
| **Domaine Core** | `tla-intern`..`tla-pcal`, `xtask` | `0` crate | Moteur classique TLC/SANY/PlusCal, `5W2H`, Mermaid et serveur MCP de `7` outils. |
| **Adaptateur JIT** | `jit/` | Isolé | Évaluateur Cranelift `flat-jit` et backend optionnel macOS Metal (`Auto` défaut). |
| **Adaptateur `Reals`** | `ext/` | Isolé | Rationnels exacts `Reals` jusqu'à `10^96` (`3B`, défaut ON). |
| **Adaptateur Ontologie** | `ontology/` | Isolé | Export RDF Turtle (`oxrdf`/`oxttl`) et squelettes Lean 4 (`3C`, `--tlcrs-ontology`). |

---

## Intégration Agents IA & IDEs

`tlc-rs` embarque un serveur MCP STDIO natif de `7` outils (`--tlcrs-mcp`), la sortie `ASD-STE100 5W2H` (`--tlcrs-llm`) et le JSON `tlcrs.trace.v1` (`--tlcrs-trace-json`).  
Il fournit des paquets `SKILL.md` à la demande pour Claude Code, Antigravity, OpenCode, Hermes, Cursor, Codex et Grok.

```sh
brew install tlc-rs-addons && tlc-rs-plugin install claude   # ou antigravity, opencode, hermes, cursor, codex, grok, all
tlc-rs --tlcrs-mcp-config claude                             # affiche la configuration prête à coller
```

Utilisez `--tlcrs-mcp-root <ABS_DIR>` et `--tlcrs-mcp-mode readonly` pour confiner les spécifications non fiables.  
Consultez [`wiki/02-Install-Addons-By-Harness.md`](wiki/02-Install-Addons-By-Harness.md) pour chaque harness.

---

## Documentation

| Public / Objectif | Commencer Ici |
| :--- | :--- |
| Index officiel du Wiki (éditions Humaine + LLM) | [`wiki/Home.md`](wiki/Home.md) · [`wiki/Home-LLM.md`](wiki/Home-LLM.md) |
| Développeurs découvrant TLA+ via `9` cas réels | [`wiki/07-Guided-Samples-For-Developers.md`](wiki/07-Guided-Samples-For-Developers.md) · [`examples/README.fr.md`](examples/README.fr.md) |
| Guide pratique Beyond-TLC et limites déclarées | [`wiki/10-Beyond-TLC-Practical-Guide.md`](wiki/10-Beyond-TLC-Practical-Guide.md) |
| Benchmarks, passage à l'échelle et parité Java TLC | [`wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md`](wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md) |
| Architecture, référence CLI et posture de sécurité | [`ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md) · [`CLI-REFERENCE.md`](obsidian-vault/01-Architecture/CLI-REFERENCE.md) · [`SECURITY-POSTURE.md`](obsidian-vault/04-Operations/SECURITY-POSTURE.md) |
| Notes de version `v0.10.0` et limites déclarées | [`RELEASE-NOTES-v0.10.0.md`](obsidian-vault/04-Operations/RELEASE-NOTES-v0.10.0.md) · [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) |
| Flux de contribution et règles de parité | [`CONTRIBUTING.md`](CONTRIBUTING.md) · [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) |

---

## Compilation depuis les Sources

```sh
cargo build --release
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Exécutez `cargo xtask fetch-oracle && cargo xtask doctor` pour télécharger et vérifier `tla2tools-1.8.0.jar` (`rev 8650790`).  
Consultez [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) pour toutes les règles différentielles `xtask`.

---

## Gouvernance, Licence et Attribution

- **Mainteneur et Gouvernance** : **Júlio Fábio Chagas (`samuraisatoshi`)** — voir [`wiki/05-Release-Governance.md`](wiki/05-Release-Governance.md) et [`CODEOWNERS`](.github/CODEOWNERS).
- **Sécurité** : Signalez les vulnérabilités en privé selon [`SECURITY.md`](SECURITY.md).
- **Contributeurs** : Merci à **Staszek Paśko ([`@p88h`](https://github.com/p88h))** et **`@BeLazy167`** — voir [`CONTRIBUTORS.md`](CONTRIBUTORS.md).
- **Licence** : **Licence MIT** — voir [`LICENSE`](LICENSE) et [`NOTICE`](NOTICE). Conservez les mentions de copyright de **Júlio Fábio Chagas (`samuraisatoshi`)** et **TLA+ Tools** (`Compaq`, `Microsoft`, `Microsoft Research`).
