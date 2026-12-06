# Exemple 04 — L'impasse des spaghettis (`DiningPhilosophers`)

Langues : [EN-US](README.md) | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | **FR**

---

## 1. L'histoire ludique : Trois philosophes affamés et seulement trois baguettes

Imaginez une petite table ronde dans un restaurant de ramen.
Autour de cette table sont assis **trois philosophes très polis et très affamés** : **Philosophe `0`**, **Philosophe `1`** et **Philosophe `2`**.
Devant chacun fume un bol de nouilles bien chaud.
Voici le hic : à court de couverts, le restaurant n'a posé que **trois baguettes individuelles** (`Fork 0`, `Fork 1`, `Fork 2`) sur la table — **une seule baguette entre chaque paire de voisins** !

Pour avaler une bouchée de nouilles, un philosophe a besoin de **deux baguettes** (celle à sa gauche **et** celle à sa droite). Chaque philosophe suit exactement la même règle de politesse à table :
1. Méditer profondément jusqu'à avoir faim (`"thinking"`).
2. Saisir la baguette située à sa **gauche** et la garder en main (`TakeLeft` -> `"hungry_with_left"`).
3. Attendre que la baguette à sa **droite** soit libre sur la table, puis la saisir (`TakeRight` -> `"eating"`).
4. Déguster tranquillement ses nouilles, puis reposer **les deux** baguettes sur la table (`PutDownBoth` -> `"thinking"`).

Cela paraît tout à fait inoffensif, n'est-ce pas ? Si le Philosophe `0` a faim en premier, il prend `Fork 0`, prend `Fork 1`, mange, puis repose les deux. Tout fonctionne à merveille !

**Regardez maintenant ce qui se passe si la cloche du dîner sonne et que tous les trois tendent la main à gauche à la même seconde :**
- **Philosophe `0`** tient `Fork 0` dans sa main gauche et fixe `Fork 1`... qui se trouve déjà dans la main du **Philosophe `1`** !
- **Philosophe `1`** tient `Fork 1` dans sa main gauche et fixe `Fork 2`... qui se trouve déjà dans la main du **Philosophe `2`** !
- **Philosophe `2`** tient `Fork 2` dans sa main gauche et fixe `Fork 0`... qui se trouve déjà dans la main du **Philosophe `0`** !

Personne n'a volé la baguette de son voisin. Personne n'a enfreint la moindre règle de savoir-vivre (`NoSharedFork` est respecté à `100%` !). Pourtant, personne ne reposera jamais sa baguette gauche avant d'avoir mangé, et personne ne pourra manger tant que son voisin n'aura pas reposé une baguette. **Tous les trois restent figés comme des statues pour l'éternité pendant que les nouilles refroidissent.** Ce gel circulaire s'appelle un **interblocage (*Deadlock*)** !

```mermaid
flowchart LR
    P0(("🧘 Phil 0<br/>veut Fork 1")) -- "tient à gauche" --> F0["🥢 Fork 0"]
    F0 -. "attendue à droite par" .-> P2(("🧘 Phil 2<br/>veut Fork 0"))
    P2 -- "tient à gauche" --> F2["🥢 Fork 2"]
    F2 -. "attendue à droite par" .-> P1(("🧘 Phil 1<br/>veut Fork 2"))
    P1 -- "tient à gauche" --> F1["🥢 Fork 1"]
    F1 -. "attendue à droite par" .-> P0
```

---

## 2. Où ce bug fige de vrais systèmes backend le vendredi soir

Remplacez les « Philosophes » par des **workers de virement bancaire** et les « Baguettes » par des **verrous de lignes Postgres (`SELECT ... FOR UPDATE`)** :

- **Requête A** : Virer `$10` du **Compte `0`** vers le **Compte `1`** -> verrouille le Compte `0`, attend le Compte `1`.
- **Requête B** : Virer `$20` du **Compte `1`** vers le **Compte `2`** -> verrouille le Compte `1`, attend le Compte `2`.
- **Requête C** : Virer `$30` du **Compte `2`** vers le **Compte `0`** -> verrouille le Compte `2`, attend le Compte `0`.

Chaque test unitaire portant sur un virement isolé passe à `100%`. Un test de charge sur une seule paire de comptes passe souvent à côté. Puis arrive le jour de paie : trois virements circulaires entrent en collision dans la même fenêtre de `5 ms`, et votre pool de connexions se paralyse !

---

## 3. Décoder `DiningPhilosophers.tla` ligne par ligne (sans diplôme de maths !)

Traduisons chaque élément de `DiningPhilosophers.tla` en JavaScript/Python courant :

| Ligne dans `DiningPhilosophers.tla` | Équivalent en code courant | Ce que cela signifie autour de la table |
|---|---|---|
| `Philosophers == 0..2` | `const Philosophers = [0, 1, 2]` | Les places `0`, `1` et `2` autour de la table |
| `LeftFork(p) == p` | `leftFork = (p) => p` | La gauche de Phil `0` est Fork `0` ; celle de Phil `1` est `1` ; celle de Phil `2` est `2` |
| `RightFork(p) == (p + 1) % 3` | `rightFork = (p) => (p + 1) % 3` | Le modulo `% 3` referme la table ronde ! La droite de Phil `2` reboucle sur **Fork `0`** |
| `forkHolder = [f \in Philosophers \|-> -1]` | `forkHolder = { 0: -1, 1: -1, 2: -1 }` | `-1` signifie que la baguette est posée librement sur la table |
| `forkHolder[LeftFork(p)] = -1` | `if (forkHolder[leftFork(p)] === -1)` | On ne peut saisir une baguette que si personne ne la tient déjà |
| `state' = [state EXCEPT ![p] = "hungry_with_left"]` | `nextState = { ...state, [p]: "hungry_with_left" }` | Met à jour **uniquement** le statut du philosophe `p` à l'instant suivant |
| `\E p \in Philosophers : TakeLeft(p) \/ ...` | Choisir **n'importe quel** philosophe `p` autorisé à jouer un coup | `tlc-rs` bifurque et explore **tous les ordres de service possibles** ! |
| `NoSharedFork` (`lines 37-40`) | Assertion : deux voisins qui mangent ne tiennent jamais la même baguette | Prouve que la sûreté n'est **pas** violée — personne ne s'arrache jamais une baguette ! |

---

## 4. Pourquoi `DiningPhilosophers.cfg` ne tient qu'en trois lignes

```text
INIT Init
NEXT Next
INVARIANT NoSharedFork
```

1. **Pourquoi `3` philosophes (`0..2`) au lieu de `5` ?** : Le problème historique de Dijkstra en `1965` mettait en scène `5` philosophes (`~200+` états), mais **`3` est le plus petit cercle où votre baguette gauche et votre baguette droite sont deux baguettes distinctes**. Moins de philosophes = `14` états au total et un film du bug limpide en `4` images !
2. **Pourquoi garder `INVARIANT NoSharedFork` s'il n'échoue jamais ?** : Pour illustrer une leçon d'ingénierie essentielle ! Remarquez que `tlc-rs` s'arrête avec **`exit=11` (`DEADLOCK_REACHED`)**, et **non** `exit=12` (`INVARIANT_VIOLATED`). Toutes vos assertions d'intégrité des données (`NoSharedFork`) peuvent être `100%` au vert pendant que votre serveur de production est totalement gelé !
3. **Pourquoi n'avons-nous PAS passé `-deadlock` sur la ligne de commande ?** : Dans TLC, l'option `-deadlock` *désactive* en réalité la détection d'interblocage. En laissant la vérification activée par défaut (**ON**), `tlc-rs` inspecte chaque état atteignable et demande : *« Au moins un philosophe peut-il encore bouger à partir d'ici ? »* Lorsque la réponse est **« Zéro coup possible ! »**, il prend le gel sur le fait !

---

## 5. Regarder le film du gel en `4` images dans `report.tsv`

Ouvrez [`report.tsv`](report.tsv) (ou [`report.html`](report.html) dans un navigateur) et lisez les étapes `STEP_DELTA` comme une bande dessinée :

- **Image 1 (`<Init>`)** : Tout le monde est à `"thinking"`, et les trois baguettes reposent sur la table (`forkHolder = 0:>-1, 1:>-1, 2:>-1`).
- **Image 2 (`TakeLeft` par Phil `0`)** : Phil `0` prend `Fork 0` (`forkHolder[0] = 0`). `Fork 1` et `Fork 2` sont encore sur la table.
- **Image 3 (`TakeLeft` par Phil `1`)** : Avant que Phil `0` ne puisse tendre la main vers `Fork 1`, **Phil `1` s'empare de `Fork 1` !** (`forkHolder[1] = 1`).
- **Image 4 (`TakeLeft` par Phil `2`)** : **Phil `2` s'empare de la dernière baguette, `Fork 2` !** (`forkHolder = 0:>0, 1:>1, 2:>2`).
  - Quelqu'un peut-il exécuter `TakeLeft` ? Non, chacun tient déjà sa baguette gauche.
  - Quelqu'un peut-il exécuter `TakeRight` ? Non, `forkHolder` ne contient plus aucune entrée à `-1` !
  - Quelqu'un peut-il exécuter `PutDownBoth` ? Non, personne n'a atteint l'état `"eating"` !
  - **`WHAT: DEADLOCK_REACHED (exit=11)` en `2 ms` !**

---

## 6. Comment corriger ce bug dans la vraie vie (et en TLA+) ?

Brisez le cercle grâce à un **ordre global d'acquisition des verrous (*Global Lock Ordering*)** — exactement la même règle que celle employée dans Postgres et les mutex du noyau Linux :
> **« Verrouillez toujours l'identifiant le plus petit en premier (`min`), puis l'identifiant le plus grand (`max`) ! »**

Pour les Philosophes `0` et `1`, leur baguette gauche (`0 < 1`, `1 < 2`) porte déjà le plus petit numéro.
Pour le **Philosophe `2`**, les baguettes qui l'entourent sont `Fork 2` et `Fork 0`. Au lieu d'attraper `Fork 2` en premier, obligez le Philosophe `2` à viser **`Fork 0` d'abord** ! Désormais, si `Phil 0` tient déjà `Fork 0`, `Phil 2` patiente **les mains vides**, laissant `Fork 2` libre sur la table afin que `Phil 1` puisse manger, terminer son bol et débloquer toute la tablée !
