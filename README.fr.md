# tlc-rs (`tla-rs`)

Langues : [EN-US](README.md) | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | **FR**

`tlc-rs` porte en Rust le vérificateur de modèles (**model checker**) **TLC**, l'analyseur sémantique **SANY** et le traducteur **PlusCal**.
La base de code dérive de [**TLA+ Tools 2.19** (`v1.7.4`, commit `5a47802`)](https://github.com/tlaplus/tlaplus).
**Leslie Lamport**, **Yuan Yu** et l'équipe TLA+ Tools ont créé l'implémentation Java de référence en amont.

`tlc-rs` garantit une **parité des résultats octet par octet** avec la référence Java TLC 2.19 épinglée (`tla2tools.jar`) à travers `12` règles d'évaluation (`rulers`) automatisées via `xtask` et `139 / 139` spécifications comparables de `tlaplus/Examples`.
Sur `MCLamportMutex`, `tlc-rs` s'exécute **`1.24x` plus vite** avec `1` worker et **`1.87x` plus vite** avec `8` workers (`98.8%` d'efficacité de cycles).
Sur la vivacité temporelle (`MCFlashWithMutexLive`), `tlc-rs` s'exécute **`12.81x` plus vite** (`0.470 s` contre `6.020 s`) en utilisant **`9.76x` moins de RAM**.
Sur les modèles de débogage interactif (`DieHard`, `252` états), `tlc-rs` termine **`10.8x` plus vite** (`0.065 s` contre `0.702 s`).

---

## Pourquoi choisir `tlc-rs` : Vérification formelle native et autonome

`tlc-rs` est un moteur autonome de vérification formelle prêt pour la production dédié aux spécifications **TLA+** et **PlusCal**.
Les ingénieurs, pipelines CI/CD, charges cloud et agents de codage exécutent `tlc-rs` comme un unique binaire natif sans installer Java.

1. **Zéro JVM et zéro dépendance externe** :
   - Déployez un seul exécutable natif autonome (`0` crate tiers, `0` runtime JVM) sur macOS et Linux (`aarch64`, `x86_64`).
   - Éliminez la latence de chargement de classes, les pauses du GC et le réglage manuel du tas `-Xmx` en local comme en CI.
2. **Compatibilité directe avec `TLC 2.19` et équivalence octet par octet** :
   - Acceptez les options classiques de `tlc2.TLC` (`-config`, `-workers`, `-dfid`, `-deadlock`, `-continue`, `-coverage`, `-recover`, `-dump`, `-fp`, `-seed`).
   - Prenez en charge toutes les directives `.cfg` (`INIT`/`NEXT`, `SPECIFICATION`, `CONSTANT =`, `CONSTANT <-`, Model Values, `SYMMETRY`, `VIEW`, `CONSTRAINT`, `ACTION_CONSTRAINT`, `INVARIANT`, `PROPERTY`, `CHECK_DEADLOCK`, `ASSUME`).
   - Reproduisez à l'identique les sorties, décomptes d'états, empreintes, codes de sortie et contre-exemples de `tla2tools.jar v1.7.4` sur les `12` suites différentielles de parité Java TLC.
3. **Haut débit multicœur, vivacité temporelle rapide et faible empreinte RAM** :
   - Passez à l'échelle sans verrou sur `8` cœurs avec `98.8%` d'efficacité de cycles (`64` fragments `AtomicFpShard` et files `WorkerQueue` de `128 B`).
   - Vérifiez les propriétés temporelles `WF`/`SF` de `7.2x` à `23.2x` plus vite que TLC en Java (`SapPricingBr2027_Liveness`, `MCFlashWithMutexLive`).
   - Réduisez la mémoire par état atteignable de `4.6x` à `29x`, exécutant des millions d'états sur des VM compactes.
4. **PlusCal, pré-validation SANY, traces structurées et serveur MCP intégrés** :
   - Traduisez PlusCal (`--tlcrs-pcal`) et validez la sémantique TLA+ / `.cfg` (`--tlcrs-sany`) en `< 5 ms`.
   - Préservez `100%` de la sortie standard `TLC 2.19` tout en proposant des contre-exemples JSON (`--tlcrs-trace-json`), des bilans `5W2H` (`--tlcrs-llm`), des chronologies HTML (`--tlcrs-report-html`) et un serveur MCP STDIO (`--tlcrs-mcp`).

### Capacités autonomes en un coup d'œil

| Capacité | Java `tla2tools.jar` (`TLC 2.19`) | `tlc-rs` autonome | Impact mesuré en vérification |
|---|---|---|---|
| **Runtime et chaîne logicielle** | Requiert OpenJDK (`150+ MiB` de JRE) | Binaire natif unique (`0` crate externe, `0` JVM) | Installation immédiate en CI, conteneurs, postes locaux et environnements isolés |
| **Pré-validation et petits modèles** | `0.702 s` (`DieHard`, démarrage à froid JVM) | **`0.065 s`** (`DieHard`) ; `< 5 ms` via `--tlcrs-sany` | Boucle éditer-vérifier **`10.8x` plus rapide** |
| **Recherche BFS multicœur de sûreté** | `3.84 s` (`MCLamportMutex`, `12`W) | **`2.05 s`** (`MCLamportMutex`, `8`W) | Temps réel **`1.87x` plus rapide** (`98.8%` d'efficacité sur `8` cœurs) |
| **Vivacité temporelle (`WF` / `SF`)** | `6.020 s` (`MCFlashWithMutexLive`) ; `8.936 s` (`SapPricingBr2027`) | **`0.470 s`** (`MCFlash`) ; **`0.385 s`** (`SapPricingBr2027`) | Recherche tableau + SCC de Tarjan **`12.81x` à `23.20x` plus rapide** |
| **Densité mémoire (`Peak RSS`)** | `622 – 1,408 B / état` (`712 – 2,221 MiB` sur `MCFlash`) | **`135 – 168 B / état`** (`227.6 MiB` sur `MCFlash`) | **`4.6x` à `29x` moins de RAM** (VM cloud `4x–8x` plus petites) |
| **Parité avec la référence Java TLC 2.19** | Référence Java TLC (`v1.7.4`, `5a47802`) | Vérifié face à `tla2tools.jar` sur `12` règles `xtask` | `267/267` sûreté, `297/297` éval., `392/392` CLI, `27/27` vivacité, `139/139` `Examples` (`0` diff) |

---

## Documentation technique (`obsidian-vault/`)

Toute la documentation technique suit la norme **ASD-STE100** et reflète la base de code `v0.1.0` :

- **Wiki Officiel (Édition Humaine + Édition LLM par chapitre)** : [`wiki/Home.md`](wiki/Home.md) · [`wiki/Home-LLM.md`](wiki/Home-LLM.md)
- **Parité Java TLC 2.19 et benchmarks de vérification TLA+ (`tlc-rs` contre `tla2tools.jar`)** : [`wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md`](wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md)
- **Exemples guidés pour développeurs (`9` pages dédiées pas à pas sans prérequis mathématique)** : [`wiki/07-Guided-Samples-For-Developers.md`](wiki/07-Guided-Samples-For-Developers.md)
- **Index du coffre documentaire et ordre de lecture** : [`obsidian-vault/README.md`](obsidian-vault/README.md)
- **Architecture système et les `11` crates de l'espace de travail** : [`obsidian-vault/01-Architecture/ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md)
- **Options CLI, codes de sortie, extensions `--tlcrs-*` et `tla-seal`** : [`obsidian-vault/01-Architecture/CLI-REFERENCE.md`](obsidian-vault/01-Architecture/CLI-REFERENCE.md)
- **Prémisses opérationnelles, normalisation et preuves d'équivalence** : [`obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md)
- **Limites déclarées de la plateforme et de parité Java TLC** : [`obsidian-vault/02-Verification/DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md)
- **Progression du passage à l'échelle multicœur (`Seed` jusqu'à `H9`)** : [`obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md`](obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md)
- **Recensement de l'espace de conception de performance et impasses rejetées** : [`obsidian-vault/03-Performance/PERFORMANCE-CENSUS.md`](obsidian-vault/03-Performance/PERFORMANCE-CENSUS.md)
- **Vérification des systèmes complexes et impact sur l'infrastructure cloud** : [`obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md`](obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md)
- **État mesuré du projet et procédures CI** : [`obsidian-vault/04-Operations/PROJECT-STATUS.md`](obsidian-vault/04-Operations/PROJECT-STATUS.md)
- **Chaîne d'approvisionnement zéro dépendance et posture SAST** : [`obsidian-vault/04-Operations/SECURITY-POSTURE.md`](obsidian-vault/04-Operations/SECURITY-POSTURE.md)

### Différences architecturales par rapport à Java TLC (`v1.7.4` contre `v0.1.0`)

| Dimension | Java `tla2tools.jar` (`v1.7.4`) | `tlc-rs` (`v0.1.0`) | Référence |
|---|---|---|---|
| **Prémisse du portage** | Implémentation Java de référence (`5a47802`) | `.refs/tla2tools.jar` est l'unique référence Java TLC ; les combinaisons non prises en charge retournent le code `2` ; les fautes d'évaluation sont mappées sur `EC` | [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) |
| **Démarrage** | Chargement de classes JVM + JIT (`0.702 s` sur `DieHard`) | Binaire natif AOT (`0.065 s` sur `DieHard` — **`10.8x` plus vite**) | [`PROJECT-STATUS.md`](obsidian-vault/04-Operations/PROJECT-STATUS.md) |
| **Valeurs** | Objets Java polymorphes `Value` alloués sur le tas (*heap*) | **`enum Value` de `16 B`** (niche `Option<Value>` de `16 B`) ; `Bool`, `Int`, `Str`, `Interval`, `ModelValue` (`8 B`) utilisent `0 B` sur le tas | [`ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md) |
| **Évaluateur** | Nœuds `ActionItemList`, `ContextEnumerator` et `ValueExcept` sur le tas | `NextActs<'a>` sur la pile (`40 B` `Copy`), quantificateurs à 1/2 var sur la pile, `eval_borrowed` + `select_ref`, emplacements `NodeInfo`, `EXCEPT` à 1/2 niveaux | [`CPU-SCALING-CAMPAIGN.md`](obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md) |
| **Hachage** | Itération UTF-16 en deux passes sur les chaînes et tableaux d'état temporaires | Pas ASCII de `8 B` (`Fp64::extend_ascii_str`) et `StateMut::fingerprint_plain` sans allocation | [`ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md) |
| **Multicœur** | `FPSet` et files partagés sous verrous JVM et ramasse-miettes (GC) | Copies de `Tool` et `Action` par worker, `unshared_copy` lors du vol de tâches, `64` fragments `AtomicFpShard`, `WorkerQueue` de `128 B` (**`98.8%` d'efficacité**) | [`CPU-SCALING-CAMPAIGN.md`](obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md) |
| **Équivalence** | Référence Java TLC 2.19 | Polynômes `Fp64` et ordre des `Tok` identiques, `fault::replay` sur le thread principal, porte MD5 `-workers 1`, `tests/pool.rs` (`1..8`W), `12` règles | [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) |

---

## Progression du passage à l'échelle multicœur (`Seed` jusqu'à `H9`)

Les mesures par compteurs matériels suivent `4` métriques (où le plus bas est le meilleur) sur `MCLamportMutex` (`724,274` états distincts, `2,729,079` générés) : `Inst. 1W`, `Cycles 8W`, `CPU 8W` et `Temps réel 8W`.

| Étape | Statut | Inst. 1W (`B`) | Cycles 1W (`B`) | Cycles 8W (`B`) | CPU 8W (`s`) | Temps réel 8W (`s`) | Évolution architecturale |
|---|---|---:|---:|---:|---:|---:|---|
| **Seed** | `Remplacé` | `276.57` | `69.31` | `148.07` | `45.84` | `5.88` | Ligne de base initiale (`+114%` d'inflation de cycles en multicœur) |
| **H1** | `Remplacé` | `262.34` | `64.74` | `141.66` | `44.21` | `5.72` | Emprunt de `Tuple.elems` et `SetEnum::with_elem` |
| **H2** | **`Rejeté`** | `261.96` | `64.70` | `140.48` | `44.62` | `5.80` | `enqueue_all` différé à `32` états affamant les workers (`+0.27 s` temps réel) |
| **H3** | `Remplacé` | `216.67` | `51.04` | `97.49` | `30.80` | `4.10` | Quantificateurs 1/2 var sur la pile, `lookup_ref`, `FastOp::DotDot`, réutilisation de `s1` |
| **H4** | `Remplacé` | `183.11` | `40.66` | `87.39` | `26.99` | `3.52` | `NextActs` sur la pile (`40 B` `Copy`), `eval_borrowed`, `select_ref` |
| **H5** | `Remplacé` | `184.20` | `40.24` | `66.37` | `27.63` | `3.59` | `ModelValue` `Copy` de `8 B`, `Tool::worker_copy`, découpage de `SharedList` (`>256`) |
| **H6** | `Remplacé` | `172.31` | `38.51` | `66.38` | `27.64` | `3.60` | Pas de `8 B` dans `extend_ascii_str`, emplacements `NodeInfo`, `EXCEPT` à 1/2 niveaux |
| **H7** | `Remplacé` | `172.31` | `38.51` | `65.73` | `27.38` | `3.47` | `64` fragments sans verrou `AtomicFpShard` (`fp >> 58`) + tri parallèle |
| **H8** | `Remplacé` | `172.06` | `38.51` | `54.25` | `22.59` | `2.86` | `WorkerQueue` de `128 B` avec vol par niveau + validation groupée des traces |
| **H9 (`v0.1.0`)** | **`Adopté`** | **`171.62`** | **`38.51`** | **`38.96`** | **`16.22`** | **`2.05`** | Dés-partage de `StateMut` au vol + dés-partage de `Action.con` + compteurs groupés (**`98.8%` d'efficacité de cycles**) |

---

## Performances mesurées (`tlc-rs v0.1.0` face à Java `tla2tools.jar v1.7.4`)

Matériel de banc d'essai : Apple M2 Max (`8` cœurs de performance et `4` cœurs d'efficacité, mesuré le `2026-12-04`).

| Axe | `tlc-rs` (`Seed`) | `tlc-rs` (`v0.1.0`) | Java `tla2tools.jar` | `v0.1.0` face à Java / `Seed` |
|---|---:|---:|---:|---|
| **Temps réel, `MCLamportMutex` (1W)** | `20.77 s` | **`12.14 s`** | `~15.0 s` | **`1.24x` plus rapide que le jar** (`-41.6%` face à `Seed`) |
| **Temps réel, `MCLamportMutex` (multi-W)** | `5.88 s` (`8`W) | **`2.05 s`** (`8`W) | `3.84 s` (`12`W) | **`1.87x` plus rapide que le jar** (`-65.1%` face à `Seed`) |
| **CPU total, `MCLamportMutex`** | `45.84 s` (`8`W) | **`16.22 s`** (`8`W) | `19.37 s` (`4`W) | **`1.19x` moins de CPU que le jar** (`-64.6%` face à `Seed`) |
| **Cycles, `MCLamportMutex` (8W)** | `148.07 B` | **`38.96 B`** | — | **`-73.7%` cycles · `98.8%` d'efficacité sur 8 cœurs** |
| **Instructions, `MCLamportMutex`** | `277.07 B` | **`171.62 B`** (`IPC 4.41`) | — | **`-38.1%` (`-105.5 B` instructions)** |
| **Temps réel, `DieHard` (`252` états)** | `0.065 s` | **`0.065 s`** | `0.702 s` | **`10.8x` plus rapide que le jar** (`0` démarrage JVM) |
| **RSS crête, `MCLamportMutex`** | `134 MB` | **`129 MB`** | `167 MB` (`-Xmx48m`) | **`1.29x` moins de mémoire que le jar** |

`-workers 1` demeure identique à l'octet près au moteur séquentiel (`md5 a5873b981361887050cf2b804d6c18a3`).

---

## Vérification des systèmes complexes et impact sur l'infrastructure

Les grandes machines à états distribuées génèrent des millions d'états composites pour lesquels la RAM crête (`GiB`) et le produit mémoire-temps (`GiB·s`) dominent la facturation cloud.
Consultez [`obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md`](obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md) pour l'audit cloud `x86_64` (`5.69M` transitions) et les tableaux de dimensionnement des VM :

| Métrique (Audit cloud Xeon `2` vCPU) | `tlc-rs` face à `tla2tools.jar` (`v1.7.4`) | Impact sur l'infrastructure |
|---|---|---|
| **Densité RSS crête** | **`134.8 – 168.1 B / état`** contre `622.3 – 1,408.4 B / état` | Réduit l'empreinte mémoire des conteneurs et VM d'un facteur **`4.61x` à `28.96x`** |
| **Coût mémoire-temps (`GiB·s`)** | **`1.08 GiB·s`** contre `12.57 GiB·s` (`UploadPipeline`, `3.01M` transitions) | Réduit le coût des conteneurs facturés à la RAM (`Fargate` / `K8s`) de **`4.66x` à `75.80x`** |
| **Plancher de mémoire contrainte** | **`19.03 s` (`117.4 MiB`)** contre **`OutOfMemoryError`** Java `-Xmx64m` (`153.8 MiB`) | Élimine l'emballement du GC JVM (`-Xmx128m` `+43.5%` temps réel) et les crashs OOM |
| **Dimensionnement cloud (`10M–50M` états)** | VM orientées calcul **`2 – 16 GiB`** (`c7i`) contre VM mémoire **`16 – 128 GiB`** (`r7i`) | Réduit la gamme d'instances cloud d'un facteur **`4x` à `8x`** avec `100%` de la précision de `TLC 2.19` |

---

## État de la parité en `v0.1.0` (`12 / 12` règles au vert)

Le dossier `golden/` conserve le manifeste versionné ainsi que le motif d'exclusion documenté pour chaque règle d'évaluation.

| Règle (`Ruler`) | Résultat | Périmètre |
|---|---|---|
| `check-check` | **`267 / 267`** | Totaux d'états BFS de sûreté, profondeurs et contre-exemples |
| `eval-check` | **`297 / 297`**, `1` exclu | Évaluateur BFS borné (`1,000` états) et ordre des successeurs |
| `cli-check` | **`295 / 295`**, décisions **`294 / 294`**, dirigés **`87 / 0`** | Options CLI du processus, stdout/stderr et codes de sortie |
| `liveness-check` | **`27 / 27`**, `1` exclu | Propriétés temporelles, équité `WF`/`SF` et traces en lasso |
| `help-check` | **`285 / 285`** | Rubriques d'aide LLM scellées par intégrité et requêtes `--help-llm` |
| `limits-check` | **`18 / 18`** (`0` diff) | Limites de mémoire, temps, sortie, disque, options et signaux |
| `robust-check` | **`699`** cas (**`671`** égaux, **`0`** diff, `0` panique) | `29` recettes d'entrées malformées plus `18` exécutions concurrentes |
| `pcal-port` | **`89 / 89`** comparables | AST de l'analyseur `pcal.trans` |
| `pcal-labels` | **`93 / 93`** | `-reportLabels` et rapport de renommage des symboles |
| `pcal-ast-raw` | **`89 / 89`** | `AST.toString()` octet par octet |
| `pcal-gen` | **`88 / 88`** | Module TLA+ généré `BEGIN TRANSLATION` octet par octet |
| `pcal-crc` | **`10 / 10`** | Fenêtres d'avertissement CRC-32 de `pcal.Validator` dans SANY |

`SKIPPED_GROUPS` dans `xtask/src/domain/spec_case.rs:80` exclut `CodePlexBug08` avant les exécutions de corpus conformément à la politique de nommage du propriétaire.
Consultez [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) pour l'ensemble des exclusions déclarées et des refus d'options retournant le code `2`.

---

## Installer, compiler, tester et exécuter

### Installer via Homebrew, Script Distant ou Harnesses d'Agents

```sh
# 1. Homebrew Tap (macOS et Linux — binaire classique ou plugins choisis)
brew tap samuraisatoshi/tap
brew install tlc-rs                                         # binaire CLI classique seul
brew install tlc-rs-addons && tlc-rs-plugin install grok    # optionnel : antigravity, claude, opencode, codex, grok, hermes, cursor, all

# 2. Installateur distant en 1 ligne avec vérification SHA-256 (Linux / macOS)
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh | sh
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh | sh -s -- --host antigravity,grok

# 3. Découverte directe depuis GitHub
npx skills add samuraisatoshi/tlc-rs -g
```

Ou téléchargez manuellement l'archive et vérifiez `SHA256SUMS.txt` depuis [**GitHub Releases**](https://github.com/samuraisatoshi/tlc-rs/releases/latest) (voir [`addons/homebrew/README.fr.md`](addons/homebrew/README.fr.md)) :

```sh
# Exemple (Linux x86_64 ou macOS Apple Silicon : ajustez TARGET en conséquence)
TAG="v0.1.0"
TARGET="x86_64-unknown-linux-gnu"   # ou aarch64-apple-darwin, x86_64-apple-darwin, aarch64-unknown-linux-gnu
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/tlc-rs-${TAG}-${TARGET}.tar.gz"
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/SHA256SUMS.txt"
grep "tlc-rs-${TAG}-${TARGET}.tar.gz" SHA256SUMS.txt | shasum -a 256 -c -
tar -xzf "tlc-rs-${TAG}-${TARGET}.tar.gz"
install -m 0755 "tlc-rs-${TAG}-${TARGET}/tlc-rs" ~/.local/bin/tlc-rs
```

### Compiler depuis les sources

Exécutez ces `4` commandes avant tout `push` :

```sh
cargo build --release
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Cargo place le binaire optimisé dans `target/release/tlc-rs` :

```sh
target/release/tlc-rs -config MySpec.cfg MySpec.tla
target/release/tlc-rs -workers 8 -config MySpec.cfg MySpec.tla
```

Exécuter les règles CI de niveau 1 sans Java ni `.refs/` (en s'appuyant sur `corpus/` et `golden/` versionnés) :

```sh
cargo run --release -q -p xtask -- pcal-port --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-labels --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-ast-raw --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-gen --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-crc --corpus corpus/pcal-examples
cargo run --release -q -p xtask -- help-check --binary target/release/tlc-rs --work <new-dir>
```

Récupérer `.refs/` et lancer l'ensemble du corpus ainsi que les règles face au `.jar` en direct :

```sh
cargo xtask fetch-oracle
cargo xtask doctor
cargo run --release -q -p xtask -- check-check
cargo run --release -q -p xtask -- eval-check
cargo run --release -q -p xtask -- cli-check --binary target/release/tlc-rs --work <new-dir>
cargo run --release -q -p xtask -- liveness-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs --work <new-dir>
cargo run --release -q -p xtask -- limits-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs
cargo run --release -q -p xtask -- robust-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs --specs 27 --concurrent-specs 18 --work <new-dir>
```

---

## Rapports LLM `5W2H`, télémétrie en direct et exemples guidés (`examples/`)

`tlc-rs` préserve à `100%` la sortie standard `stdout` de `TLC 2.19` tout en ajoutant des fonctionnalités optionnelles pensées pour les ingénieurs logiciels et les agents IA :

- **Rapports LLM `5W2H` ASD-STE100 + `STEP_DELTA` (`--tlcrs-llm`)** : Émet des enregistrements économes en tokens `WHAT / WHY / WHERE / WHEN / WHO / HOW_MUCH / HOW`, accompagnés de traces compactes par différences d'état (`STEP_DELTA`) et d'alertes de vacuité sur les actions mortes (`-coverage`).
- **Contre-exemples JSON déterministes (`--tlcrs-trace-json`)** : Génère `tlcrs.trace.v1` RFC 8259 (`steps` avec `before`/`changes`, `violated_property` et `replay_command`) prêt à être converti en tests de non-régression.
- **PlusCal et pré-validation SANY sans JVM (`--tlcrs-pcal`, `--tlcrs-sany`, `--tlcrs-translate`)** : Traduit PlusCal (`88/88` parité) et valide `.tla`/`.cfg` en `< 5 ms` sans Java.
- **Serveur MCP natif embarqué & Skill *Lazy Reader* (`--tlcrs-mcp`, `.agents/skills/tlc-rs/`)** : Connecte `tlc-rs` directement à **Claude Code**, **OpenCode**, **Antigravity**, **OpenAI Codex**, **Grok**, **Hermes** et **Cursor** (`tlc-rs --tlcrs-mcp-config all`) sans dépendance externe, avec une skill **ASD-STE100** à 3 niveaux (`SKILL.md <= 45` lignes).
- **Add-ons découplés Multi-Hôtes, Security Proxy & Statecharts Mermaid ([`addons/`](addons/README.fr.md))** : Bundles optionnels de plugins (`addons/plugins/`), confinement Zero-Trust `HTTPS/mTLS/OAuth2 <-> STDIO` (`--tlcrs-mcp-root`, `--tlcrs-mcp-mode`) et génération Mermaid `stateDiagram-v2` (`addons/statechart/`) sans impact sur le CLI classique.
- **Developer Coach adapté à l'audience (`--tlcrs-explain`)** : Adapte les diagnostics entre développeurs humains et agents LLM (`ASD-STE100`).
- **Chronologie HTML autonome (`--tlcrs-report-html <file>`)** : Génère un rapport visuel sans aucune dépendance externe avec badges de preuve, barres de couverture d'actions et cartes de deltas de variables.
- **Requête et contrôle en direct sans verrou (`--tlcrs-runs`)** : Échantillonne la télémétrie des workers toutes les `250 ms` afin que les agents (`query` -> `DECISION=KEEP|PAUSE|STOP`) et les ingénieurs (tableau de bord `watch`) puissent superviser les exécutions ou sauvegarder des points de reprise sans perte (`pause`).
- **Exemples racontés par l'histoire (`examples/`)** : Neuf problèmes exécutables (dont `DiningPhilosophers`, `TokenBucket` en PlusCal et la tarification SAP S/4HANA de la réforme fiscale brésilienne de `2027`) expliqués sans jargon de méthodes formelles en [**EN-US**](examples/README.md), [**PT-BR**](examples/README.pt-BR.md), [**ES**](examples/README.es.md) et [**FR**](examples/README.fr.md).

---

## Structure de l'espace de travail (`Workspace`)

| Crate | Rôle |
|---|---|
| `tla-intern` | Attribue des identifiants d'internement `Tok` séquentiels à l'échelle du processus |
| `tla-msg` | Stocke les codes `EC`, les modèles de messages `MP` et la configuration des limites |
| `tla-syntax` | Découpe en lexèmes et analyse syntaxiquement les modules TLA+ et les fichiers `.cfg` |
| `tla-pcal` | Analyse, valide, renomme, traduit et calcule les sommes de contrôle de PlusCal |
| `tla-sema` | Construit les graphes sémantiques, résout `INSTANCE` et vérifie les niveaux |
| `tla-value` | Implémente `Value` sur `16 B`, `SharedList<T>`, `Fp64` et le formatage d'affichage |
| `tla-eval` | Pré-résout `NodeInfo` et évalue les états, les actions et `ENABLED` |
| `tla-check` | Exécute le parcours BFS séquentiel, le BFS à `8` workers, le DFID et la vivacité temporelle |
| `tla-seal` | Vérifie les sceaux d'intégrité SHA-256 du texte d'aide LLM embarqué |
| `tla-cli` | Expose l'interface CLI `tlc-rs`, l'allocateur par dalles (*slab*), les limites `--tlcrs-*` et l'historique |
| `xtask` | Pilote les extractions de référence Java TLC, les vérifications de corpus et les `12` règles de parité |

---

## Politique de gouvernance du dépôt

**Júlio Fábio Chagas (`samuraisatoshi`)** gouverne `tlc-rs` selon des règles open source à branche `main` protégée :

- **Branche `main` protégée** : Les envois directs (`push`), les `force-push` et la suppression de la branche `main` sont refusés pour tous les utilisateurs, administrateurs compris.
- **Flux par Fork et Pull Request** : Les contributeurs créent un fork du dépôt, passent toutes les portes CI et de parité Java TLC, et respectent [`CONTRIBUTING.md`](CONTRIBUTING.md).
- **Approbation du propriétaire du code** : Chaque pull request requiert l'approbation [`CODEOWNERS`](.github/CODEOWNERS) (`@samuraisatoshi`) et est fusionnée par *Squash Merge*.
- **Divulgation responsable des vulnérabilités** : Signalez en privé tout défaut de sûreté mémoire ou de justesse de vérification conformément à [`SECURITY.md`](SECURITY.md).
- **Forks et travaux dérivés** : Toute copie, fork ou œuvre dérivée doit conserver l'intégralité des mentions de licence et d'attribution ci-dessous.

---

## Licence et attributions

`tlc-rs` est distribué sous **licence MIT** — voir [`LICENSE`](LICENSE) et [`NOTICE`](NOTICE).

- **Implémentation et refonte en Rust (`tlc-rs`)** : Copyright (c) 2026 **Júlio Fábio Chagas ([`samuraisatoshi`](https://github.com/samuraisatoshi))**.
- **TLA+ Tools en amont (`v1.7.4`, `5a47802`)** : Copyright (c) 2003 **Compaq** ; 2003, 2017 **Microsoft** ; 2019 **Microsoft Research**.
- **Auteurs en amont** : **Leslie Lamport**, **Yuan Yu**, **Markus Alexander Kuppe** et les contributeurs de [**TLA+ Tools**](https://github.com/tlaplus/tlaplus).

Les travaux dérivés doivent conserver les avis de droit d'auteur et d'attribution tant pour **Júlio Fábio Chagas (`samuraisatoshi`)** que pour **TLA+ Tools**.
La commande `xtask fetch-oracle` télécharge `tla2tools.jar` uniquement à titre de binaire externe de référence Java TLC ; ce dépôt ne le redistribue pas.
