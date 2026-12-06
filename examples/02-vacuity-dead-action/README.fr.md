# Exemple 02 — L'alarme incendie débranchée (`PaymentEscrow`)

Langues : [EN-US](README.md) | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | **FR**

---

## 1. L'histoire du quotidien : Un test `100%` vert qui n'a rien testé du tout

Imaginez un inspecteur de sécurité venu contrôler les sprinklers anti-incendie d'un hôtel.
L'inspecteur entre dans le hall, fixe le plafond pendant cinq minutes, ne voit aucune fuite d'eau, tamponne **« CONFORME — `0` ERREUR »**, puis rentre chez lui.
Ce que personne n'avait remarqué : **le fil situé derrière le boîtier rouge « BRISER LA GLACE EN CAS D'INCENDIE » n'avait jamais été branché !**

En vérification formelle (tout comme en tests unitaires !), les ingénieurs appellent ce piège la **vacuité (*vacuity*)** : une règle passe à `100%` uniquement parce qu'un bug a empêché le chemin de code risqué de s'exécuter une seule fois !

---

## 2. Où cela vous piège dans de vrais systèmes backend

Regardez `PaymentEscrow.tla` — un paiement de marketplace bloquant `$100` sous séquestre (*escrow*) entre un acheteur (`buyer`) et un vendeur (`seller`) :
1. L'acheteur dépose `$100` sur le compte séquestre (`status` : `"created"` -> `"funded"`).
2. Chemin nominal : le vendeur expédie le colis et reçoit les `$100` (`status` : `"funded"` -> `"settled"`).
3. Chemin de remboursement (`RefundOnExpired`) : si le vendeur ne donne plus signe de vie et que `status = "expired"`, on rembourse les `$100` à l'acheteur !

**Repérez le bug sournois** : parcourez tout le fichier `.tla`. **Personne n'a jamais écrit l'action d'expiration qui fait passer `status` de `"funded"` à `"expired"` !**

```mermaid
flowchart LR
    C["created<br/>buyer=100, escrow=0"] -->|FundEscrow| F["funded<br/>buyer=0, escrow=100"]
    F -->|ReleaseEscrow| S["settled<br/>seller=100, escrow=0"]
    E["expired<br/>(ÎLE INACCESSIBLE !)"] -.->|"RefundOnExpired (0 exécution !)"| R["refunded"]
```

Même si vous aviez glissé un énorme bug de double remboursement dans `RefundOnExpired` (`buyer' = buyer + 99999`), `ConservationOfFunds` **continuerait de réussir avec `exit=0`** parce que `RefundOnExpired` ne s'exécute jamais !

---

## 3. Décoder `PaymentEscrow.tla` en code courant

| Extrait TLA+ dans `PaymentEscrow.tla` | Signification en code courant |
|---|---|
| `buyer' = buyer - 100 /\ escrow' = escrow + 100` | Débit + crédit comptables atomiques au sein de la même transaction SQL |
| `UNCHANGED seller` | `next.seller = seller` (le solde du vendeur ne bouge pas encore) |
| `status = "expired"` (ligne `30`) | `if (status === "expired")` — une condition de garde qui attend un état qui n'existe jamais ! |
| `ConservationOfFunds == buyer + seller + escrow = 100` | Assertion comptable : l'argent n'est jamais créé à partir de rien ni perdu en route |

---

## 4. Pourquoi `PaymentEscrow.cfg` + `-coverage 1` sont indissociables

```text
INIT Init
NEXT Next
INVARIANT ConservationOfFunds
```

- **Pourquoi aucune `CONSTANT` dans le `.cfg` ?** : Un solde fixe de `$100` suffit ici, car nous traquons un **bug d'atteignabilité d'état**, et non un problème d'arrondi.
- **Pourquoi `-coverage 1` sur la CLI vous sauve la mise** :
  - Sans `-coverage 1`, Java TLC comme `tlc-rs` affichent simplement *« Model checking completed. No error has been found. »*
  - Avec `-coverage 1`, `tlc-rs` compte le nombre d'états produits par chaque action, repère `0` sur `RefundOnExpired` et déclenche immédiatement un avertissement explicite dans le résumé `5W2H` comme dans le rapport HTML !

---

## 5. Lire le verdict (`report.tsv` et `report.html`)

Observez les lignes `2`, `5`, `6` et `7` de `report.tsv` :
- **`WHAT`** : `VALID_EXHAUSTIVE` (`exit=0`, `proof=yes`) — aucun des `3` états atteignables n'a perdu d'argent.
- **`WHY`** : `Configured properties hold. Warning: 1 action(s) generated 0 states (RefundOnExpired).`
- **`WHO`** : `dead_actions=RefundOnExpired` (`dead_count=1`).
- **Comment corriger le bug** : Ajoutez une action `ExpireOrder` (`status = "funded" /\ status' = "expired" /\ UNCHANGED <<buyer, seller, escrow>>`) afin que la branche d'expiration devienne réellement atteignable et vérifiée !
