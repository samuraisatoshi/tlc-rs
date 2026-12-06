# Exemple 05 — Le livreur de pizzas maladroit (`UnfairChannel`)

Langues : [EN-US](README.md) | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | **FR**

---

## 1. L'histoire ludique : `100%` occupé, `0%` rassasié (*Livelock* contre *Deadlock*)

Dans **l'Exemple 04 (`DiningPhilosophers`)**, tout le monde s'était figé comme une statue (`CPU = 0%`).
Imaginez maintenant la catastrophe inverse : **tout le monde court dans tous les sens en transpirant (`CPU = 100%`), aucune erreur n'est journalisée, et vous mourrez quand même de faim !**

Vous commandez une pizza bien chaude (`Send` -> `"in_transit"`).
1. Un livreur maladroit enfourche son scooter, roule dans un nid-de-poule juste devant la pizzeria et fait tomber votre pizza sur le bitume (`DropPacket` -> `"lost"`).
2. La cuisine voit l'alerte et enfourne aussitôt une pizza de remplacement (`Retransmit` -> `"in_transit"`).
3. Le livreur remonte sur son scooter, reprend **exactement le même nid-de-poule** et fait tomber la nouvelle pizza (`DropPacket` -> `"lost"`) !

La pizzeria est-elle bloquée ? **Non** — les fours tournent à plein régime et les scooters roulent sans arrêt (aucun interblocage !).
Quelqu'un a-t-il volé de l'argent ou corrompu une commande ? **Non** — toutes les règles de sûreté sont respectées !
Pourtant, minuit sonne, `2,000` pizzas jonchent le trottoir, et votre dîner (`delivered = TRUE`) n'arrive **jamais**.
En TLA+, cette roue de hamster infinie s'appelle un **contre-exemple en lasso (*Lasso Counterexample*)** : un chemin droit menant à une boucle qui se répète éternellement.

```mermaid
flowchart LR
    S1["Étape 1 : ready<br/>delivered = FALSE"] -->|Send| S2["Étape 2 : in_transit<br/>(DÉBUT DU LASSO !)"]
    S2 -->|DropPacket| S3["Étape 3 : lost"]
    S3 -->|Retransmit| S2
    S2 -. "Deliver (possible, jamais choisi !)" .-> S4["done<br/>delivered = TRUE"]
```

---

## 2. Où ce phénomène fait flamber la facture cloud en backend

Pensez à un consommateur Kafka ou à un worker de webhook doté d'une politique de réessai agressive **sans recul exponentiel (*backoff*) ni file de lettres mortes (*Dead-Letter Queue*)**, ou à deux workers en verrouillage optimiste qui annulent mutuellement leurs transactions en boucle :
- Les sondes de santé Kubernetes renvoient `200 OK`.
- Grafana affiche `50,000` réessais/min (`0` crash, `0` interblocage).
- Pendant ce temps, les webhooks des clients restent prisonniers d'une tempête infinie de réessais `in_transit <-> lost` !

---

## 3. Décoder `UnfairChannel.tla` en code courant

| Extrait TLA+ dans `UnfairChannel.tla` | Signification en code courant |
|---|---|
| `Spec == Init /\ [][Next]_vars /\ WF_vars(Next)` | Démarrer à `Init`, enchaîner des transitions `Next`, et **interdire au système de rester indéfiniment inactif** (`WF_vars` = équité faible / *Weak Fairness*) |
| `EventualDelivery == <>(delivered = TRUE)` | Le losange `<>` signifie **« Tôt ou tard » (*Eventually*)** : chaque chronologie d'exécution doit finir par atteindre `delivered = TRUE` |
| Pourquoi `WF_vars(Next)` ne suffit pas | `WF_vars(Next)` dit seulement *« continue d'avancer d'étape en étape »*. Or alterner `DropPacket <-> Retransmit`, **c'est** avancer d'étape en étape ! Pour obliger `Deliver` à finir par passer alors qu'elle redevient sans cesse disponible, il faut de l'**équité forte (*Strong Fairness*)** : `SF_vars(Deliver)` ! |

---

## 4. Pourquoi `UnfairChannel.cfg` diffère des configurations de sûreté

```text
SPECIFICATION Spec
PROPERTY EventualDelivery
```

1. **Pourquoi `SPECIFICATION Spec` au lieu de `INIT` / `NEXT` ?** : Sans hypothèse d'équité (`WF_vars`), TLC objecterait : *« Et si l'univers s'arrêtait tout simplement de tourner à l'étape 1 ? »* Utiliser `SPECIFICATION Spec` écarte ces faux positifs d'« univers figé » afin que `tlc-rs` ne signale que de **vraies boucles d'actions** (`DropPacket <-> Retransmit`).
2. **Pourquoi `PROPERTY` au lieu de `INVARIANT` ?** : Un `INVARIANT` inspecte **un instantané isolé** à la fois (*« Est-ce que `balance >= 0` à cet instant précis ? »*). Impossible de savoir si une pizza finira *tôt ou tard* par arriver en regardant une seule photo ! `PROPERTY` inspecte des **chronologies entières** à la recherche de cycles infinis (`exit=13`).
3. **Pourquoi `-deadlock -lncheck final` sur la ligne de commande ?** : Une fois la pizza livrée (`chan = "done"`), notre petite histoire touche à sa fin (`-deadlock` évite d'ajouter une boucle artificielle sur soi), et `-lncheck final` vérifie tous les cycles du graphe en une seule passe rapide à la fin.

---

## 5. Lire le lasso dans `report.tsv`

Regardez la ligne `8` de [`report.tsv`](report.tsv) :
- **`WHAT`** : `TEMPORAL_VIOLATED` (`exit=13`, `proof=no`).
- **`LASSO_START_STEP 2`** : Indique immédiatement à l'ingénieur comme à votre agent LLM, **sans la moindre devinette**, l'endroit exact où la boucle infinie se referme !
  - **Étape 1 (`<Init>`)** : `chan="ready"`, `delivered=FALSE`.
  - **Étape 2 (`Send`)** *(Début du lasso)* : `chan="in_transit"`.
  - **Étape 3 (`DropPacket`)** : `chan="lost"` -> `Retransmit` reboucle directement vers **l'Étape 2 (`chan="in_transit"`)** pour l'éternité !
- **Comment corriger le bug** : Bornez le nombre de réessais (`retries < 3`, exactement comme une *Dead-Letter Queue* en production) ou ajoutez `/\ SF_vars(Deliver)` à `Spec` lorsque vous modélisez un canal réseau qui ne peut pas perdre `100%` des paquets éternellement !
