# Exemple 03 — Deux fans et un tout dernier siège de concert (`BrokenMutex`)

Langues : [EN-US](README.md) | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | **FR**

---

## 1. L'histoire du quotidien : Le siège VIP vendu deux fois

Il ne reste plus **qu'un seul** siège au premier rang (`1A`) pour le concert de ce soir (`lockFree = TRUE`).
Deux fans — **Alice (`p1`)** et **Bob (`p2`)** — appuient sur « Acheter maintenant » à la même milliseconde :
1. Le téléphone d'Alice demande au serveur : *« Le siège `1A` est-il libre ? »* (`ObserveFree(p1)`). Le serveur répond : **« Oui ! »**
2. Une demi-milliseconde plus tard — **avant que le paiement d'Alice ne soit enregistré** — le téléphone de Bob demande : *« Le siège `1A` est-il libre ? »* (`ObserveFree(p2)`). Comme Alice ne l'a pas encore marqué vendu, le serveur répond : **« Oui ! »**
3. Alice marque le siège `1A` comme vendu et entre dans le carré VIP (`EnterCS(p1)`).
4. Bob marque lui aussi le siège `1A` comme vendu et s'installe sur **exactement le même fauteuil VIP** (`EnterCS(p2)`) !

Résultat : deux fans furieux, une seule chaise, et un directeur de salle très embarrassé.

---

## 2. Où cela vous piège dans de vrais systèmes backend

Tout développeur backend a déjà écrit par mégarde ce bug **Vérifier-puis-Agir (*Check-Then-Act* / TOCTOU)** au moins une fois :

```python
# BUG : Vérifier à l'étape A et mettre à jour à l'étape B sans verrou atomique !
if redis.get("seat_1A_free") == "true":      # <- ObserveFree (p1 et p2 passent tous les deux !)
    redis.set("seat_1A_free", "false")       # <- EnterCS (p1 et p2 entrent tous les deux !)
    charge_credit_card(user)
```

En recette (QA), un testeur qui clique dans un navigateur ne tombe **jamais** dans cette fenêtre d'une microseconde. `tlc-rs` teste **tous les entrelacements possibles de threads** et fait éclater le bug au grand jour en `2 ms` !

```mermaid
sequenceDiagram
    participant P1 as Alice (p1)
    participant DB as Drapeau lockFree
    participant P2 as Bob (p2)
    Note over P1,P2: Étape 1 (Init) : lockFree = TRUE
    P1->>DB: Étape 2 : ObserveFree(p1) -> voit TRUE !
    P2->>DB: Étape 3 : ObserveFree(p2) -> voit ENCORE TRUE !
    P1->>DB: Étape 4 : EnterCS(p1) -> passe lockFree = FALSE (p1 dans "cs")
    P2->>DB: Étape 5 : EnterCS(p2) -> entre aussi dans "cs" ! BOUM (exit=12)
```

---

## 3. Décoder `BrokenMutex.tla` en code courant

| Extrait TLA+ dans `BrokenMutex.tla` | Signification en code courant |
|---|---|
| `pc = [p \in Proc \|-> "idle"]` | `pc = { p1: "idle", p2: "idle" }` (l'étape où se trouve chaque thread à cet instant) |
| `ObserveFree(p)` (`lines 12-16`) | Vérifie `lockFree = TRUE` et avance `pc[p]` vers `"entering"`, **tout en laissant `lockFree` à `TRUE` !** |
| `EnterCS(p)` (`lines 18-21`) | Fait passer `pc[p]` de `"entering"` à `"cs"` sans revérifier `lockFree` ! |
| `(pc[p] = "cs" /\ pc[q] = "cs") => p = q` | *« Si le worker `p` et le worker `q` sont tous deux dans `"cs"`, c'est forcément le même worker ! »* |

---

## 4. Pourquoi `BrokenMutex.cfg` utilise exactement deux threads

```text
INIT Init
NEXT Next
CONSTANT Proc = {p1, p2}
INVARIANT MutualExclusion
```

- **Pourquoi `{p1, p2}` au lieu de `16` threads ?** : Deux personnes suffisent amplement pour s'asseoir sur la même chaise ! Limiter `Proc` à `{p1, p2}` réduit l'espace de recherche à `9` états distincts pour produire un contre-exemple court, limpide et immédiat à lire.

---

## 5. Observer la collision dans `report.tsv` (`STEP_DELTA`)

Remarquez comment `STEP_DELTA` n'affiche **que le champ qui a changé** à chaque étape, économisant les tokens des LLM comme les yeux des humains :

1. **Étape 1 (`<Init>`)** : `pc=(p1 :> "idle" @@ p2 :> "idle"); lockFree=TRUE` — Le siège est libre.
2. **Étape 2 (`ObserveFree`)** : `pc=(p1 :> "entering" @@ p2 :> "idle")` — Alice l'a vu libre !
3. **Étape 3 (`ObserveFree`)** : `pc=(p1 :> "entering" @@ p2 :> "entering")` — Bob l'a vu libre lui aussi !
4. **Étape 4 (`EnterCS`)** : `pc=(p1 :> "cs" @@ p2 :> "entering"); lockFree=FALSE` — Alice s'assoit.
5. **Étape 5 (`EnterCS`)** : `pc=(p1 :> "cs" @@ p2 :> "cs")` — **COLLISION (`exit=12`, `INVARIANT_VIOLATED`)** : Bob s'assoit sur les genoux d'Alice !

- **Comment corriger le bug** : Fusionnez `ObserveFree` et `EnterCS` en une seule opération atomique de type *Compare-And-Swap* (`CAS` / `SELECT ... FOR UPDATE`) où la vérification `lockFree = TRUE` et l'écriture `lockFree' = FALSE` ont lieu simultanément !
