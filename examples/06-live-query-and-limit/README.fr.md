# Exemple 06 — Le rouleau infini de tickets de boulangerie (`UnboundedQueue`)

Langues : [EN-US](README.md) | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | **FR**

---

## 1. L'histoire ludique : Un distributeur de tickets qui ne manque jamais de papier

Entrez dans une boulangerie de quartier très fréquentée. Près de la porte trône un distributeur rouge de tickets en papier (`#1`, `#2`, `#3`...).
Chaque fois qu'un client pousse la porte (`Produce`), l'appareil imprime `nextId` et incrémente le compteur (`nextId' = nextId + 1`).
Même lorsque le boulanger a servi tout le monde (`Consume`) et que la file d'attente est vide (`queue = <<>>`), **le compteur de papier ne revient jamais à zéro** — le client suivant reçoit `#4`, `#5`, ..., `#999,999` !

Demandez maintenant au pauvre `tlc-rs` de vérifier *« tous les états possibles de cette boulangerie »* :
- File vide avec `nextId = 1` ? Nouvel état !
- File vide avec `nextId = 2` ? Nouvel état !
- File vide avec `nextId = 10,000,000` ? Encore un tout nouvel état !

Chaque débutant écrit ce bug dès son tout premier modèle TLA+. Sans garde-fous, un vérificateur de modèles classique engloutit silencieusement `64 GiB` de RAM jusqu'à geler votre ordinateur portable !

---

## 2. Comment `tlc-rs` protège les ingénieurs et les agents IA en temps réel

Plutôt que de piloter à l'aveugle pendant qu'un processus brûle du CPU en tâche de fond, `tlc-rs` offre aussi bien aux **humains** qu'aux **LLM** un tableau de bord en direct (`live.tsv` rafraîchi toutes les `250 ms` sans aucun verrou sur les workers) ainsi que des freins coopératifs :

```mermaid
flowchart LR
    RUN["tlc-rs --tlcrs-history<br/>--tlcrs-max-time 2s"] -->|"toutes les 250 ms"| LIVE["live.tsv<br/>(télémétrie sans verrou)"]
    LIVE --> AGENT["Agent IA :<br/>tlc-rs --tlcrs-runs query"]
    LIVE --> HUMAN["Ingénieur :<br/>tlc-rs --tlcrs-runs watch"]
    AGENT -->|"DECISION = KEEP / PAUSE / STOP"| CTRL["pause (sauvegarde un point de reprise)<br/>ou stop (arrêt propre exit=4)"]
    HUMAN --> CTRL
```

---

## 3. Décoder `UnboundedQueue.tla` en code courant

| Extrait TLA+ dans `UnboundedQueue.tla` | Signification en code courant |
|---|---|
| `queue = <<>>` | `queue = []` (un tableau/séquence vide ; `<<1, 2>>` correspond à `[1, 2]`) |
| `Append(queue, nextId)` | `[...queue, nextId]` (ajoute un ticket à la fin de la file) |
| `Len(queue) > 0` et `Tail(queue)` | `if (queue.length > 0) queue = queue.slice(1)` (retire le premier client servi) |
| `nextId' = nextId + 1` | **Le coupable !** Aucune garde `nextId <= MAX_ID`, d'où une infinité d'états |
| `\A i \in 1..Len(queue) : queue[i] < nextId` | Les tableaux TLA+ sont indexés à partir de `1` ! Chaque ticket dans la file possède un identifiant strictement inférieur à `nextId` |

---

## 4. Pourquoi `UnboundedQueue.cfg` + les options CLI fonctionnent main dans la main

```text
INIT Init
NEXT Next
INVARIANT MonotonicIds
```

- **Pourquoi n'y a-t-il aucune clause `CONSTRAINT` dans `UnboundedQueue.cfg` ?** : C'est volontaire ! Nous avons laissé `nextId` sans plafond afin que vous puissiez observer à quoi ressemble une explosion d'états dans [`live-query.tsv`](live-query.tsv), [`live-watch.txt`](live-watch.txt) et [`report.tsv`](report.tsv).
- **Comment `--tlcrs-max-time 2s` protège votre machine** : S'arrête proprement au bout de `2` secondes avec **`exit=4` (`LIMIT_STOPPED`)** et inscrit **`proof=no`** afin que ni un humain ni un LLM ne confonde une exécution bornée dans le temps avec une preuve exhaustive !
- **Comment borner proprement le modèle lorsque vous voulez une preuve exhaustive (`exit=0`)** : Ajoutez `StateConstraint == nextId <= 5 /\ Len(queue) <= 3` dans le fichier `.tla` ainsi que `CONSTRAINT StateConstraint` dans le fichier `.cfg` (ou passez `-dfid 6` pour une recherche en profondeur bornée, comme le fait `verify-oracle.sh` !).

---

## 5. Lire la télémétrie en direct et le rapport final

1. **Requête IA en plein vol ([`live-query.tsv`](live-query.tsv))** :
   - En `7` lignes ASD-STE100, un LLM lit `states_s=273370`, `d_queue_s=+705` (la file grossit de `+705` états/s au lieu de se vider vers `0` !), `novelty_pct=50`, `b_per_state=105`, ainsi que les commandes exactes `pause` / `stop`.
2. **Tableau de bord terminal pour l'ingénieur ([`live-watch.txt`](live-watch.txt))** :
   - Affiche d'un seul coup d'œil l'étape courante, la profondeur BFS `388..389`, l'efficacité des workers `100%`, la RAM `3 MiB` et le débit.
3. **Rapport final ([`report.tsv`](report.tsv))** :
   - `WHAT: LIMIT_STOPPED`, `exit=4`, `proof=no` après avoir exploré `146,790` états distincts en `2.0 s` avec `0` violation d'invariant.
