# Exemplo 04 — O Impasse do Lámen (`DiningPhilosophers`)

Idiomas: [EN-US](README.md) | **PT-BR** | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. A História Lúdica: Três Filósofos Famintos e Apenas Três Hashis

Imagine uma mesinha redonda num restaurante de lámen.
Sentados ao redor da mesa estão **três filósofos muito educados e famintos**: **Filósofo `0`**, **Filósofo `1`** e **Filósofo `2`**.
Diante de cada um há uma tigela fumegante de macarrão.
Só tem um porém: faltaram talheres na cozinha, e o garçom colocou **apenas três hashis avulsos** (`Fork 0`, `Fork 1`, `Fork 2`) sobre a mesa — **um único hashi entre cada par de vizinhos**!

Para dar uma garfada no macarrão, cada filósofo precisa de **dois hashis** (o da sua esquerda **e** o da sua direita). Todos seguem exatamente a mesma etiqueta à mesa:
1. Meditar profundamente até bater a fome (`"thinking"`).
2. Pegar o hashi da **esquerda** e segurá-lo firme (`TakeLeft` -> `"hungry_with_left"`).
3. Esperar até que o hashi da **direita** fique livre na mesa e então pegá-lo (`TakeRight` -> `"eating"`).
4. Comer feliz da vida e devolver **ambos** os hashis para a mesa (`PutDownBoth` -> `"thinking"`).

Parece inofensivo, certo? Se o Filósofo `0` sentir fome primeiro, ele pega `Fork 0`, pega `Fork 1`, come e devolve os dois. Tudo funciona às mil maravilhas!

**Agora veja o que acontece se o sino do jantar tocar e os três esticarem o braço esquerdo exatamente no mesmo segundo:**
- O **Filósofo `0`** segura `Fork 0` na mão esquerda e fica encarando `Fork 1`... que já está na mão do **Filósofo `1`**!
- O **Filósofo `1`** segura `Fork 1` na mão esquerda e fica encarando `Fork 2`... que já está na mão do **Filósofo `2`**!
- O **Filósofo `2`** segura `Fork 2` na mão esquerda e fica encarando `Fork 0`... que já está na mão do **Filósofo `0`**!

Ninguém arrancou o hashi da mão de ninguém. Ninguém quebrou uma única regra de etiqueta (`NoSharedFork` é `100%` respeitada!). Mesmo assim, ninguém jamais vai soltar o hashi esquerdo antes de comer, e ninguém consegue comer enquanto o vizinho não soltar um hashi. **Os três ficam petrificados feito estátuas para sempre enquanto o lámen esfria.** Esse congelamento circular é um **Deadlock**!

```mermaid
flowchart LR
    P0(("🧘 Fil 0<br/>quer Fork 1")) -- "segura à esq." --> F0["🥢 Fork 0"]
    F0 -. "desejado à dir. por" .-> P2(("🧘 Fil 2<br/>quer Fork 0"))
    P2 -- "segura à esq." --> F2["🥢 Fork 2"]
    F2 -. "desejado à dir. por" .-> P1(("🧘 Fil 1<br/>quer Fork 2"))
    P1 -- "segura à esq." --> F1["🥢 Fork 1"]
    F1 -. "desejado à dir. por" .-> P0
```

---

## 2. Onde Isso Congela Sistemas de Backend Reais na Sexta à Noite

Troque "Filósofos" por **workers de transferência bancária / Pix** e "Hashis" por **locks de linha no Postgres (`SELECT ... FOR UPDATE`)**:

- **Requisição A**: Transferir `$10` da **Conta `0`** para a **Conta `1`** -> trava a Conta `0`, aguarda a Conta `1`.
- **Requisição B**: Transferir `$20` da **Conta `1`** para a **Conta `2`** -> trava a Conta `1`, aguarda a Conta `2`.
- **Requisição C**: Transferir `$30` da **Conta `2`** para a **Conta `0`** -> trava a Conta `2`, aguarda a Conta `0`.

Todo teste unitário de transferência isolada passa `100%`. Testes de carga num único par de contas muitas vezes deixam passar. Aí chega o quinto dia útil, três transferências circulares colidem na mesma janela de `5 ms` e o seu pool de conexões trava por completo!

---

## 3. Decifrando `DiningPhilosophers.tla` Linha por Linha (Sem Precisar de Diploma de Matemática!)

Vamos traduzir cada pedacinho do `DiningPhilosophers.tla` para JavaScript/Python do dia a dia:

| Linha em `DiningPhilosophers.tla` | Equivalente em Código Comum | O Que Significa na Mesa de Jantar |
|---|---|---|
| `Philosophers == 0..2` | `const Philosophers = [0, 1, 2]` | Lugares `0`, `1` e `2` ao redor da mesa |
| `LeftFork(p) == p` | `leftFork = (p) => p` | A esquerda do Fil `0` é `Fork 0`; do Fil `1` é `1`; do Fil `2` é `2` |
| `RightFork(p) == (p + 1) % 3` | `rightFork = (p) => (p + 1) % 3` | O módulo `% 3` fecha a mesa redonda! A direita do Fil `2` dá a volta para **`Fork 0`** |
| `forkHolder = [f \in Philosophers \|-> -1]` | `forkHolder = { 0: -1, 1: -1, 2: -1 }` | `-1` significa que o hashi está livre em cima da mesa |
| `forkHolder[LeftFork(p)] = -1` | `if (forkHolder[leftFork(p)] === -1)` | Só é permitido pegar um hashi se ninguém estiver segurando ele |
| `state' = [state EXCEPT ![p] = "hungry_with_left"]` | `nextState = { ...state, [p]: "hungry_with_left" }` | Atualiza **apenas** o estado do filósofo `p` para o próximo instante |
| `\E p \in Philosophers : TakeLeft(p) \/ ...` | Escolha **qualquer** filósofo `p` que possa fazer uma jogada válida | O `tlc-rs` ramifica e testa **todas as ordens possíveis à mesa**! |
| `NoSharedFork` (`lines 37-40`) | Asserção: dois vizinhos comendo jamais dividem o mesmo hashi | Prova que a segurança (**safety**) **não** foi violada — ninguém disputou o mesmo hashi no braço! |

---

## 4. Por Que o `DiningPhilosophers.cfg` Tem Apenas Três Linhas

```text
INIT Init
NEXT Next
INVARIANT NoSharedFork
```

1. **Por que `3` filósofos (`0..2`) em vez de `5`?**: A história clássica de Dijkstra em `1965` usava `5` filósofos (`~200+` estados), mas **`3` é o menor círculo onde o seu hashi da esquerda e o da direita são objetos diferentes**. Menos filósofos = `14` estados no total e um filme nítido de `4` quadros mostrando o bug!
2. **Por que manter `INVARIANT NoSharedFork` se ela nunca falha?**: Para ensinar uma lição valiosa de engenharia! Repare que o `tlc-rs` sai com **`exit=11` (`DEADLOCK_REACHED`)**, e **não** `exit=12` (`INVARIANT_VIOLATED`). Todas as suas asserções de integridade de dados (`NoSharedFork`) podem estar `100%` verdes enquanto o seu servidor de produção está completamente congelado!
3. **Por que NÃO passamos `-deadlock` na CLI?**: No TLC, a flag `-deadlock` na verdade *desativa* a checagem de deadlock. Deixando a verificação padrão **LIGADA**, o `tlc-rs` inspeciona cada estado alcançável e pergunta: *"Pelo menos um filósofo consegue se mexer a partir daqui?"* Quando a resposta é **"Zero jogadas possíveis!"**, ele pega o travamento no pulo!

---

## 5. Assista ao Filme do Congelamento em `4` Quadros no `report.tsv`

Abra [`report.tsv`](report.tsv) (ou [`report.html`](report.html) no navegador) e leia os quadros `STEP_DELTA` como uma tirinha em quadrinhos:

- **Quadro 1 (`<Init>`)**: Todos estão `"thinking"`, e os três hashis descansam livres na mesa (`forkHolder = 0:>-1, 1:>-1, 2:>-1`).
- **Quadro 2 (`TakeLeft` pelo Fil `0`)**: O Fil `0` pega `Fork 0` (`forkHolder[0] = 0`). `Fork 1` e `Fork 2` continuam na mesa.
- **Quadro 3 (`TakeLeft` pelo Fil `1`)**: Antes que o Fil `0` alcance `Fork 1`, **o Fil `1` pega `Fork 1`!** (`forkHolder[1] = 1`).
- **Quadro 4 (`TakeLeft` pelo Fil `2`)**: **O Fil `2` pega o último hashi, `Fork 2`!** (`forkHolder = 0:>0, 1:>1, 2:>2`).
  - Alguém pode executar `TakeLeft`? Não, todos já seguram o hashi da esquerda.
  - Alguém pode executar `TakeRight`? Não, sobraram zero entradas `-1` em `forkHolder`!
  - Alguém pode executar `PutDownBoth`? Não, ninguém chegou a `"eating"`!
  - **`WHAT: DEADLOCK_REACHED (exit=11)` em `2 ms`!**

---

## 6. Como Corrigir Isso na Vida Real (e em TLA+)?

Quebre o ciclo com **Ordenação Global de Locks** — exatamente a mesma regra usada em bancos Postgres e nos mutexes do kernel Linux:
> **"Trave sempre o menor ID primeiro (`min`), e só depois o maior ID (`max`)!"**

Para os Filósofos `0` e `1`, o hashi da esquerda (`0 < 1`, `1 < 2`) já é o menor número.
Já para o **Filósofo `2`**, os hashis ao seu redor são `Fork 2` e `Fork 0`. Em vez de pegar `Fork 2` primeiro, faça o Filósofo `2` tentar pegar **`Fork 0` primeiro**! Agora, se o `Fil 0` já estiver segurando `Fork 0`, o `Fil 2` aguarda **de mãos vazias**, deixando `Fork 2` livre na mesa para que o `Fil 1` coma, termine e destrave a mesa inteira!
