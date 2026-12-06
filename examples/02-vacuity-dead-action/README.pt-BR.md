# Exemplo 02 — O Alarme de Incêndio Desligado da Tomada (`PaymentEscrow`)

Idiomas: [EN-US](README.md) | **PT-BR** | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. A História do Dia a Dia: Um Teste `100%` Verde Que Não Testou Nada

Imagine um inspetor de segurança testando os sprinklers de incêndio de um hotel.
Ele entra no saguão, olha para o teto durante cinco minutos, não vê uma única gota d'água vazando, carimba **"APROVADO — `0` ERROS"** e vai para casa feliz.
O pequeno detalhe que ninguém percebeu: **o fio atrás da caixinha vermelha "QUEBRE O VIDRO EM CASO DE INCÊNDIO" nunca foi conectado!**

Em verificação formal (e em testes unitários!), os engenheiros chamam essa armadilha de **vacuidade**: uma regra passa `100%` apenas porque um bug impediu que o caminho crítico do código fosse sequer executado!

---

## 2. Onde Isso Te Morde em Sistemas de Backend Reais

Olhe para o `PaymentEscrow.tla` — um checkout de marketplace que retém `$100` em custódia (*escrow*) entre um comprador (`buyer`) e um vendedor (`seller`):
1. O comprador deposita `$100` na conta de custódia (`status`: `"created"` -> `"funded"`).
2. Caminho feliz: O vendedor despacha o pacote e recebe os `$100` (`status`: `"funded"` -> `"settled"`).
3. Caminho de reembolso (`RefundOnExpired`): Se o vendedor sumir do mapa e `status = "expired"`, devolva os `$100` para o comprador!

**Encontre o bug traiçoeiro**: Vasculhe o arquivo `.tla` inteiro. **Ninguém jamais escreveu a ação de timeout que muda `status` de `"funded"` para `"expired"`!**

```mermaid
flowchart LR
    C["created<br/>buyer=100, escrow=0"] -->|FundEscrow| F["funded<br/>buyer=0, escrow=100"]
    F -->|ReleaseEscrow| S["settled<br/>seller=100, escrow=0"]
    E["expired<br/>(ILHA INALCANÇÁVEL!)"] -.->|"RefundOnExpired (0 execuções!)"| R["refunded"]
```

Se você tivesse programado um bug absurdo de reembolso duplo dentro de `RefundOnExpired` (`buyer' = buyer + 99999`), a invariante `ConservationOfFunds` **ainda passaria com `exit=0`** simplesmente porque `RefundOnExpired` nunca roda!

---

## 3. Decifrando `PaymentEscrow.tla` em Código do Dia a Dia

| Trecho TLA+ em `PaymentEscrow.tla` | Significado em Código Comum |
|---|---|
| `buyer' = buyer - 100 /\ escrow' = escrow + 100` | Débito + crédito atômicos no livro-razão dentro da mesma transação de banco |
| `UNCHANGED seller` | `next.seller = seller` (o saldo do vendedor ainda não se mexe) |
| `status = "expired"` (linha `30`) | `if (status === "expired")` — uma guarda esperando por um estado que nunca existe! |
| `ConservationOfFunds == buyer + seller + escrow = 100` | Asserção contábil: dinheiro jamais surge do nada nem desaparece |

---

## 4. Por Que `PaymentEscrow.cfg` + `-coverage 1` São Inseparáveis

```text
INIT Init
NEXT Next
INVARIANT ConservationOfFunds
```

- **Por que não há `CONSTANT` no `.cfg`?**: Um saldo fixo de `$100` basta aqui porque estamos caçando um **bug de alcançabilidade de estados**, e não um bug de arredondamento.
- **Por que o `-coverage 1` na CLI salva a sua pele**:
  - Sem `-coverage 1`, tanto o TLC em Java quanto o `tlc-rs` dizem apenas *"Model checking completed. No error has been found."*
  - Com `-coverage 1`, o `tlc-rs` conta quantos estados cada ação produziu, flagra o `0` em `RefundOnExpired` e dispara um aviso claro direto no resumo `5W2H` e no relatório HTML!

---

## 5. Lendo o Veredito (`report.tsv` & `report.html`)

Veja as linhas `2`, `5`, `6` e `7` do `report.tsv`:
- **`WHAT`**: `VALID_EXHAUSTIVE` (`exit=0`, `proof=yes`) — nenhum dos `3` estados alcançáveis perdeu dinheiro.
- **`WHY`**: `Configured properties hold. Warning: 1 action(s) generated 0 states (RefundOnExpired).`
- **`WHO`**: `dead_actions=RefundOnExpired` (`dead_count=1`).
- **Como corrigir**: Adicione uma ação `ExpireOrder` (`status = "funded" /\ status' = "expired" /\ UNCHANGED <<buyer, seller, escrow>>`) para que o ramo de expiração passe a ser alcançável e de fato testado!
