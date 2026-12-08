# Exemples `tlc-rs` — TLA+ sans larmes (aucun doctorat requis)

Langues : [EN-US](README.md) | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | **FR**

La plupart des ingénieurs logiciels n'ont jamais lu l'ouvrage de Leslie Lamport, et vous n'avez pas besoin de le lire aujourd'hui.
Voyez `tlc-rs` comme **un simulateur de vol pour votre architecture backend** : vous écrivez une minuscule esquisse de `40` lignes de votre machine à états, et `tlc-rs` rejoue **chaque situation de compétition (*race condition*), coupure réseau, ordre de réessai et cas limite possible** en quelques millisecondes, avant même que vous n'écriviez la moindre migration de base de données.

---

## 1. La pierre de Rosette TLA+ (les symboles traduits en code du quotidien)

TLA+ n'a l'air intimidant au premier abord que parce qu'il utilise des symboles mathématiques au lieu d'accolades. Voici l'intégralité du vocabulaire employé dans ce dossier :

| Ce que vous voyez dans `.tla` | Équivalent courant en TypeScript / Python / SQL | Signification en français clair |
|---|---|---|
| `VARIABLES state, balance` | `let state; let balance;` / colonnes de table SQL | Les champs conservés en mémoire ou dans votre base de données |
| `CONSTANT Proc` | `env.WORKERS` / paramètre de fixture de test | Entrées fixes injectées depuis le fichier `.cfg` |
| `/\` (en début de ligne) | `&&` (ET logique) | **Toutes** les conditions et mises à jour listées se produisent ensemble |
| `\/` (en début de ligne) | `\|\|` (OU logique) | **N'importe laquelle** de ces branches peut se produire à l'étape suivante |
| `x = 10` contre `x' = 20` | `if (x === 10) { next.x = 20; }` | `x` est la valeur **maintenant** ; `x'` (*prime*) est la valeur **après cette étape** |
| `UNCHANGED <<a, b>>` | `next.a = a; next.b = b;` | Promet explicitement que `a` et `b` restent intacts lors de cette étape |
| `[p \in Proc \|-> "idle"]` | `Object.fromEntries(Proc.map(p => [p, "idle"]))` | Crée un dictionnaire associant à chaque `p` la valeur `"idle"` |
| `[pc EXCEPT ![p] = "cs"]` | `{ ...pc, [p]: "cs" }` | Clone le dictionnaire `pc` et ne met à jour que la clé `p` |
| `\E p \in Proc : Action(p)` | `Proc.some(p => Action(p))` | Choisit **n'importe quel** worker `p` autorisé à exécuter `Action(p)` à cet instant |
| `\A p \in Proc : Cond(p)` | `Proc.every(p => Cond(p))` | **Chaque** worker `p` doit satisfaire `Cond(p)` |
| `A => B` | `if (A) assert(B)` | Chaque fois que `A` est vrai, `B` **doit** également être vrai |
| `<>(delivered = TRUE)` | Moniteur d'expiration de SLA | Sur chaque chemin d'exécution, `delivered` finit **tôt ou tard** par passer à `TRUE` |

---

## 2. Comment `.tla`, `.cfg` et `tlc-rs` s'articulent

```mermaid
flowchart LR
    TLA["Spécification (.tla)<br/>Machine à états + règles métier"] --> BIN["tlc-rs<br/>Explore chaque entrelacement"]
    CFG["Configuration (.cfg)<br/>Petites entrées de test + règles à vérifier"] --> BIN
    BIN --> TSV["report.tsv (--tlcrs-llm)<br/>5W2H compact + STEP_DELTA pour l'IA"]
    BIN --> HTML["report.html (--tlcrs-report-html)<br/>Chronologie visuelle pour les ingénieurs"]
    BIN --> LIVE["watch / query (--tlcrs-runs)<br/>HUD en temps réel + KEEP/PAUSE/STOP"]
```

---

## 3. Les quatre règles d'or de la configuration `.cfg`

Chaque fois que vous créez un fichier `.cfg`, quatre règles simples vous épargnent des heures de confusion :

1. **`INIT` + `NEXT` contre `SPECIFICATION` (Sûreté contre Vivacité)** :
   - Vous vérifiez que « rien de grave n'arrive jamais » (`INVARIANT`, comme un solde négatif ou une double réservation) ou l'absence d'interblocages ? Utilisez `INIT Init` et `NEXT Next`.
   - Vous vérifiez que « ce qui est attendu finit bien par arriver » (`PROPERTY`, comme la livraison effective d'un message) ? Utilisez `SPECIFICATION Spec` afin que l'équité (`WF_vars`) écarte le cas trivial d'un système qui choisit simplement de ne rien faire.
2. **La règle du petit périmètre (gardez des ensembles `CONSTANT` minuscules)** :
   - Un test unitaire n'essaie qu'un seul chemin nominal ; `tlc-rs` essaie **toutes les combinaisons**. Ne mettez jamais `1..1000000` dans un fichier `.cfg` !
   - Deux threads (`{p1, p2}`) suffisent à piéger une situation de compétition ; trois philosophes (`0..2`) suffisent à révéler un interblocage circulaire ; trois classes fiscales suffisent à débusquer un bug de tarification ERP.
3. **La détection d'interblocage (*deadlock*) est `ON` par défaut** :
   - Si votre flux métier atteint une fin naturelle (comme `"settled"` ou `"committed"`), `tlc-rs` demande *« Et maintenant ? »* et signale un interblocage (`exit=11`) si aucune transition n'est activable.
   - Ajoutez une boucle sur soi `Completed` / `Terminated` (`UNCHANGED vars`) pour les états finaux légitimes afin que `exit=11` ne se déclenche **que** lorsque votre système se fige réellement !
4. **Passez toujours `-coverage 1` avant de célébrer un `exit=0`** :
   - Une faute de frappe dans une garde `if` (`status = "expired"` alors que rien ne passe jamais à `"expired"`) fait réussir silencieusement une règle buguée simplement parce que cette branche s'est exécutée `0` fois !
   - `-coverage 1` expose les actions mortes dans `report.tsv` (`dead_actions=...`) et affiche une bannière d'alerte bien visible dans `report.html`.

---

## 4. Visite guidée des neuf histoires

| Histoire | Spécification | Métaphore ludique | Vrai bug backend | Code | Verdict `5W2H` |
|---|---|---|---|---:|---|
| [`01-valid-exhaustive/`](01-valid-exhaustive/README.fr.md) | `TwoPhaseCommit.tla` | Réservation groupée vol + hôtel de lune de miel | Validation *split-brain* entre microservices | `0` | `VALID_EXHAUSTIVE` |
| [`02-vacuity-dead-action/`](02-vacuity-dead-action/README.fr.md) | `PaymentEscrow.tla` | Alarme incendie au fil coupé (« faux vert ») | Branche de remboursement marketplace inaccessible | `0` | `VALID_EXHAUSTIVE` *(action morte !)* |
| [`03-invariant-violation/`](03-invariant-violation/README.fr.md) | `BrokenMutex.tla` | Deux fans achetant le dernier siège VIP du concert | Course *check-then-act* sans `CAS` ni verrou | `12` | `INVARIANT_VIOLATED` |
| [`04-deadlock/`](04-deadlock/README.fr.md) | `DiningPhilosophers.tla` | `3` philosophes, `3` baguettes, `0` bouchée | Verrous Postgres `SELECT FOR UPDATE` dans le désordre | `11` | `DEADLOCK_REACHED` |
| [`05-temporal-liveness-lasso/`](05-temporal-liveness-lasso/README.fr.md) | `UnfairChannel.tla` | Livreur de pizzas maladroit qui fait tomber chaque boîte | Tempête de réessais / *livelock* (`100%` CPU, `0` progrès) | `13` | `TEMPORAL_VIOLATED` |
| [`06-live-query-and-limit/`](06-live-query-and-limit/README.fr.md) | `UnboundedQueue.tla` | Rouleau de tickets de boulangerie au papier infini | Compteur non borné / supervision `watch` et `query` en direct | `4` | `LIMIT_STOPPED` |
| [`07-sap-pricing-br-2027/`](07-sap-pricing-br-2027/README.fr.md) | `SapPricingBr2027.tla` | Camion entre États et villes (`ICMS-ST` + `ISS-ST`) | SAP `V/08` Brésil `2027` `CBS`/`IBS` et `MVA Ajustée` | `0` / `12` | `VALID` contre `VIOLATED` |
| [`08-tlcrs-self-verification/`](08-tlcrs-self-verification/README.fr.md) | `TlcrsPauseCheckpoint.tla` | Médecin passant son propre scanner (*dogfooding*) | `tlc-rs` prouvant son propre `pause` parallèle et `5W2H` | `0` / `12` | `VALID` contre `VIOLATED` |
| [`09-pluscal-agentic-workflow/`](09-pluscal-agentic-workflow/README.fr.md) | `TokenBucket.tla` | Seau à jetons débordant dans l'API Gateway | PlusCal sans JVM (`--tlcrs-pcal`) + SANY (`--tlcrs-sany`) | `0` / `12` | `VALID` contre `VIOLATED` |

---

## 5. Parité mesurée face à la référence Java TLC 2.19 (`tla2tools.jar v1.7.4`)

Chaque exemple a été exécuté à la fois sur `tlc-rs` et sur la référence amont `.refs/tla2tools.jar` (`TLC 2.19`, SHA-256 `936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`) :

| Scénario (`-workers 1 -fp 0 -seed 1`) | Sortie (`rs` / `jar`) | Générés / Distincts | Stdout normalisé | `tlc-rs` | `tla2tools.jar` |
|---|---|---|---:|---:|---:|
| `01-valid-exhaustive` | `0 / 0` | `61 / 29` | `BYTE-EXACT` | `~5 ms` | `~580 ms` |
| `02-vacuity-dead-action` | `0 / 0` | `4 / 3` | `BYTE-EXACT` | `~11 ms` | `~591 ms` |
| `03-invariant-violation` | `12 / 12` | `13 / 9` | `BYTE-EXACT` | `~8 ms` | `~575 ms` |
| `04-deadlock` | `11 / 11` | `27 / 14` | `BYTE-EXACT` | `~11 ms` | `~600 ms` |
| `05-temporal-liveness-lasso` | `13 / 13` | `5 / 4` | `BYTE-EXACT` | `~10 ms` | `~586 ms` |
| `06-live-query-and-limit` (`-dfid 6`) | `0 / 0` | `1 / 1` | `BYTE-EXACT` | `~12 ms` | `~156 ms` |
| `07-sap-pricing-br-2027` (conforme, `12` invariants) | `0 / 0` | `15 840 / 10 800` | `BYTE-EXACT` | `~200 ms` | `~1 113 ms` |
| `07-sap-pricing-br-2027` (liveness temporelle `WF_vars`) | `0 / 0` | `15 840 / 10 800` | `BYTE-EXACT` | `~385 ms` | `~8 936 ms` |
| `07-sap-pricing-br-2027` (`SYMMETRY` `{w1, w2}`) | `0 / 0` | `16 560 / 10 800` | `BYTE-EXACT` | `~196 ms` | `~963 ms` |
| `07-sap-pricing-br-2027` (projection `VIEW`) | `0 / 0` | `8 280 / 5 400` | `BYTE-EXACT` | `~91 ms` | `~812 ms` |
| `07-sap-pricing-br-2027` (`vBC` bugué) | `12 / 12` | `361 / 361` | `BYTE-EXACT` | `~12 ms` | `~672 ms` |
| `07-sap-pricing-br-2027` (crédit sans paiement Art. 47) | `12 / 12` | `1 085 / 1 085` | `BYTE-EXACT` | `~40 ms` | `~743 ms` |
| `07-sap-pricing-br-2027` (`FCI 4%` et plafond `Simples`) | `12 / 12` | `469 / 469` | `BYTE-EXACT` | `~25 ms` | `~709 ms` |
| `08-tlcrs-self-verification` (`pause` / `verdict` / `addon`) | `0 / 0` | `4 665 / 3 111` | `BYTE-EXACT` | `~22 ms` | `~1 838 ms` |
| `09-pluscal-agentic-workflow` (valide / bug) | `0 / 12` | `20 / 16` | `BYTE-EXACT` | `~16 ms` | `~1 223 ms` |

## 6. Tout exécuter et vérifier vous-même

```sh
./examples/generate-reports.sh
./examples/verify-oracle.sh
```
