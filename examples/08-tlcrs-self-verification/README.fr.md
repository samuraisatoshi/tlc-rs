# Exemple 08 — Boire Notre Propre Potion : `tlc-rs` Vérifiant `tlc-rs` Lui-Même

Langues : [EN-US](README.md) | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | **FR**

---

## 1. L'Histoire Ludique : Le Médecin Qui Passe Son Propre Scanner

Imaginez concevoir un scanner médical ultra-rapide, examiner sept patients et oublier de contrôler le circuit interne de l'appareil !
En codant directement en Rust le `pause` parallèle et le classifieur de verdict `5W2H`, une revue contradictoire a révélé des pièges classiques de concurrence (`S -> S` dans `TraceLog`, sous-graphe perdu après `fps.put`, *watchdog* impatient pendant `Stage::Checkpoint`, troncature après `4096` lignes et faux `proof=yes` quand `queue > 0`).

Au lieu de corriger à l'aveugle, **nous avons soumis les propres protocoles de `tlc-rs` à `tlc-rs` en `1 ms`** :

```mermaid
flowchart LR
    BUG["Protocole Bugué<br/>(BuggyProtocol = TRUE)"] -->|"tlc-rs (1 ms)"| E12["EXIT 12 : INVARIANT_VIOLATED<br/>Attrape la trace S -> S et le faux proof"]
    FIX["Protocole Propre aux Frontières<br/>(BuggyProtocol = FALSE)"] -->|"tlc-rs -coverage 1 (2 ms)"| E0["EXIT 0 : VALID_EXHAUSTIVE<br/>24 / 24 + 12 / 12 états prouvés"]
    E0 --> RUST["Implémenté en Rust<br/>(parallel.rs, watchdog.rs, parse.rs)"]
```

---

## 2. Trois Modèles d'Auto-Vérification dans ce Dossier

- **`TlcrsPauseCheckpoint.tla` (`24` états)** : [`TlcrsPauseCheckpoint_Buggy.cfg`](TlcrsPauseCheckpoint_Buggy.cfg) viole `TraceNeverSelfParented` (`exit=12`), tandis que [`TlcrsPauseCheckpoint.cfg`](TlcrsPauseCheckpoint.cfg) prouve les `5` invariants de concurrence et de sauvegarde atomique (`exit=0`, `proof=yes`, `dead_count=0`).
- **`TlcrsVerdictSoundness.tla` (`15` états)** : [`TlcrsVerdictSoundness_Buggy.cfg`](TlcrsVerdictSoundness_Buggy.cfg) viole `ChattyExhaustiveStillProves` / `CrossChannelParity` (`exit=12`), tandis que [`TlcrsVerdictSoundness.cfg`](TlcrsVerdictSoundness.cfg) prouve `ProofImpliesZeroQueue`, `ChattyExhaustiveStillProves`, `NeverSilentZeroByteOutput` et `CrossChannelParity` (`exit=0`, `proof=yes`).
- **`TlcrsAddonSecurityPolicy.tla` (`1 536` états, PlusCal)** : [`TlcrsAddonSecurityPolicy_Buggy.cfg`](TlcrsAddonSecurityPolicy_Buggy.cfg) détecte l'évasion `symlink_parent_missing_leaf` (`NoRootEscape`, `exit=12`), tandis que [`TlcrsAddonSecurityPolicy.cfg`](TlcrsAddonSecurityPolicy.cfg) prouve `ClassicCliSovereignty`, `NoRootEscape`, `ReadonlyZeroDiskMutation`, `StatelessNoBackgroundState` et `LeadingDashNeverExecutes` (`exit=0`, `proof=yes`).
