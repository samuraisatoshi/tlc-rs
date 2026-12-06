# Exemple 01 — Le pacte de réservation de la lune de miel (`TwoPhaseCommit`)

Langues : [EN-US](README.md) | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | **FR**

---

## 1. L'histoire du quotidien : Vol + Hôtel sans mauvaise surprise

Imaginez que vous préparez votre voyage de noces. Il vous faut **à la fois** un billet d'avion non remboursable (`r1`) **et** une chambre d'hôtel les pieds dans l'eau (`r2`).
- Si vous achetez le vol en premier et que l'hôtel affiche complet une seconde plus tard, vous vous retrouvez coincé à l'aéroport sans toit pour dormir.
- Si vous réservez l'hôtel d'abord et que l'avion est complet, vous payez une chambre vide impossible à rejoindre !

Comment un agent de voyage avisé (`TM`, le *Transaction Manager*) résout-il ce dilemme ? Grâce à un protocole de **validation en deux phases (*Two-Phase Commit*)** :
1. **Phase 1 — « Posez une option, ne débitez rien pour l'instant ! » (`Prepare`)** : L'agent appelle la compagnie aérienne et l'hôtel : *« Bloquez temporairement le siège et la chambre, et dites-moi si vous pouvez les garantir. »* L'un ou l'autre prestataire peut encore répondre *« Désolé, c'est complet ! »* (`RMChooseToAbort`).
2. **Phase 2 — « On valide tout, ou on annule tout ! » (`Commit` / `Abort`)** :
   - Uniquement si **100% des prestataires** ont répondu `"prepared"`, l'agent annonce `"committed"`.
   - Si **ne serait-ce qu'un seul** prestataire a décliné, l'agent annonce `"aborted"` et tout le monde libère son option.

---

## 2. Où cela apparaît dans de vrais systèmes backend

Dès que vous découpez un monolithe en microservices — disons **Service Commandes**, **Service Stock** et **Service Portefeuille** — un délai d'expiration HTTP (*timeout*) en plein paiement peut débiter le portefeuille du client tout en annulant la réservation de stock (syndrome du *split-brain*). `TwoPhaseCommit.tla` prouve que ce protocole de coordination ne laisse **jamais** un service à l'état `"committed"` pendant qu'un autre termine à `"aborted"`.

```mermaid
sequenceDiagram
    participant R1 as Compagnie aérienne (r1)
    participant TM as Agent de voyage (TM)
    participant R2 as Hôtel (r2)
    R1->>TM: RMPrepare(r1) ("Siège bloqué !")
    R2->>TM: RMPrepare(r2) ("Chambre bloquée !")
    Note over TM: tmPrepared == {r1, r2} (Tout le monde a dit OUI !)
    TM->>R1: TMCommit -> RMRcvCommit(r1)
    TM->>R2: TMCommit -> RMRcvCommit(r2)
```

---

## 3. Décoder `TwoPhaseCommit.tla` en code courant

| Extrait TLA+ dans `TwoPhaseCommit.tla` | Signification en code courant |
|---|---|
| `rmState = [r \in RM \|-> "working"]` | `rmState = { r1: "working", r2: "working" }` |
| `tmPrepared' = tmPrepared \cup {r}` | `tmPrepared.add(r)` (ajoute le prestataire `r` à l'ensemble des votes « OUI ») |
| `tmPrepared = RM` (dans `TMCommit`) | `tmPrepared.size === RM.size` (le garde-fou : personne ne valide tant que **tous** n'ont pas voté oui !) |
| `\E r \in RM : rmState[r] = "aborted"` | `RM.some(r => rmState[r] === "aborted")` (un seul veto annule tout le voyage) |
| `~(rmState[r1] = "committed" /\ rmState[r2] = "aborted")` | `! (rmState[r1] === "committed" && rmState[r2] === "aborted")` |

---

## 4. Pourquoi `TwoPhaseCommit.cfg` est écrit ainsi

```text
INIT Init
NEXT Next
CONSTANT RM = {r1, r2}
INVARIANT TypeOK
INVARIANT TCConsistent
```

- **Pourquoi `CONSTANT RM = {r1, r2}` (seulement `2` prestataires au lieu de `50`) ?** : Pour provoquer une catastrophe de type *split-brain*, il suffit qu'un service valide pendant qu'un autre annule. Deux services suffisent donc à tester tous les désaccords possibles (`r1` dit oui pendant que `r2` dit non, `r2` dit oui pendant que `r1` dit non, les deux disent oui, les deux disent non) en seulement **`29` états distincts** (`6` ms) !
- **Pourquoi `INVARIANT TypeOK` ?** : TLA+ est typé dynamiquement. `TypeOK` joue le rôle d'interfaces TypeScript à l'exécution afin qu'une faute de frappe comme `"commited"` (avec un `t` manquant) échoue bruyamment au lieu de contourner les règles en silence.
- **Pourquoi `Terminated` dans `Next` ?** : Une fois que les deux prestataires ont terminé (`"committed"` ou `"aborted"`), le voyage est bouclé ! Sans `Terminated` (`UNCHANGED vars`), `tlc-rs` croirait que le système s'est figé sur la ligne d'arrivée et lèverait un faux interblocage.
- **Pourquoi passer `-coverage 1` sur la ligne de commande ?** : Pour prouver que les chemins de validation **et** les chemins d'annulation se sont bel et bien exécutés (`dead_count=0`).

---

## 5. Lire le verdict (`report.tsv` et `report.html`)

- **`WHAT`** : `VALID_EXHAUSTIVE` (`exit=0`, `proof=yes`) — `tlc-rs` a exploré l'intégralité des `61` transitions et des `29` états atteignables jusqu'à `depth=8`.
- **`HOW_MUCH`** : `dead_count=0` — absolument chaque action (`RMPrepare`, `RMChooseToAbort`, `TMCommit`, `TMAbort`, `RMRcvCommit`, `RMRcvAbort`, `Terminated`) s'est déclenchée au moins une fois. Aucun angle mort !
