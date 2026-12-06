# 09 — Workflow Agentique PlusCal Sans JVM (`TokenBucket`)

**Langues :** [English](README.md) | [Português (BR)](README.pt-BR.md) | [Español](README.es.md) | **Français**

---

## Pourquoi les Agents de Code Adorent PlusCal

Les développeurs comme les agents LLM raisonnent naturellement de façon impérative (`while`, `if/else`, `:=`) avant d'écrire des relations TLA+ (`tokens' = tokens + 1 /\ UNCHANGED served`).  
Avec **`tlc-rs`**, plus besoin de JVM ni de `pcal.trans` : un seul binaire Rust gère toute la boucle :

1. **Traduire PlusCal (`--tlcrs-pcal`)** : insère ou met à jour le bloc `BEGIN/END TRANSLATION` avec ses sommes CRC-32.
2. **Validation SANY (`--tlcrs-sany`)** : vérifie syntaxe, sémantique et `.cfg` en `< 2 ms` (`proof=no`).
3. **Traduire + Prouver en Une Commande (`--tlcrs-translate`)** : traduit PlusCal puis lance l'exploration d'états.

## Analogie Concrète : *Token Bucket* d'API Gateway

Un limiteur de débit autorise une rafale maximale `MaxBurst = 2` :
- **Bug classique *off-by-one* (`BuggyRefill = TRUE`)** : écrire `when tokens <= MaxBurst` au lieu de `when tokens < MaxBurst` fait déborder le seau à `3` jetons et viole `NeverExceedMaxBurst`.

## Essayer Sans Java

```sh
tlc-rs --tlcrs-pcal TokenBucket.tla
tlc-rs --tlcrs-sany --tlcrs-llm TokenBucket.tla
tlc-rs --tlcrs-translate --tlcrs-explain -config TokenBucket_Buggy.cfg TokenBucket.tla
tlc-rs --tlcrs-translate --tlcrs-llm -config TokenBucket.cfg TokenBucket.tla
```
