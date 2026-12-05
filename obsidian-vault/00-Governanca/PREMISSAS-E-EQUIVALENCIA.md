---
title: Premissas de funcionamento, diferenças arquiteturais e garantia de equivalência
tags:
    - governanca
    - arquitetura
    - paridade
    - desempenho
updated: 2026-12-04
---

# Premissas de Funcionamento, Premissas do Port, Diferenças do Original e Garantia de Equivalência

Este documento descreve como o `tlc-rs` funciona internamente, quais premissas governam o porte a partir do Java (`TLA+ Tools 2.19 / v1.7.4`, commit `5a47802`), o que o `tlc-rs` faz de diferente do TLC original para extrair desempenho do hardware moderno, e como a equivalência byte a byte de resultado é provada.

Documentos complementares:
- Contrato e regras de engenharia: [`DNA-TLA-RS.md`](DNA-TLA-RS.md)
- Exclusões e limites medidos contra o jar: [`LIMITES-DECLARADOS.md`](LIMITES-DECLARADOS.md)
- Estado medido do projeto e procedimentos: [`../09-Dashboards/Estado-do-Projeto.md`](../09-Dashboards/Estado-do-Projeto.md)
- Campanha [ACVC](https://github.com/samuraisatoshi/acvc) de escalabilidade de CPU (1 core e 8 cores): [`../12-Scope-Docs/ACVC-CPU-SCALING.md`](../12-Scope-Docs/ACVC-CPU-SCALING.md)
- Censo de técnicas de desempenho testadas: [`../12-Scope-Docs/CENSO-DESEMPENHO.md`](../12-Scope-Docs/CENSO-DESEMPENHO.md)

---

## 1. Premissas do Port

1. **Oráculo único (`tla2tools.jar`)**: O arquivo `.refs/tla2tools.jar` (v1.7.4, commit `5a47802`, verificado por SHA-256) é a única fonte da verdade. Quando a intuição e o comportamento do jar divergem, o código reproduz o jar.
2. **Paridade byte a byte como critério de aceite**: A saída normalizada, os códigos de saída (`exit_status`), os totais de estados gerados e distintos, a profundidade da busca, o histograma de grau de saída (`outdegree`) e os contraexemplos têm de coincidir com o jar.
3. **Proibição de fallback silencioso**: Nenhuma flag ou combinação do TLC 2.19 é ignorada em silêncio. O que o porte não reproduz (como `-simulate file=`, `-simulate` com propriedade temporal, ou `-dfid` combinado com `-dump`/`-checkpoint`/`-recover`/`-coverage`/`-continue`/`-tool`) termina imediatamente com código de saída `2` e mensagem explícita.
4. **Erros de avaliação são dados, nunca `panic!`**: Qualquer erro de avaliação de especificação TLA+ produz um código `EC` (`tla-msg`) e `ValueError` idêntico ao jar. Um `panic!` não capturado pela fronteira de exceção do avaliador é tratado como defeito (`Defect`).

---

## 2. Premissas de Funcionamento (Pipeline de Execução)

O verificador opera em cinco estágios sequenciais de preparação seguidos pelo motor de busca:

| Estágio | Crate | Responsabilidade |
|---|---|---|
| **1. Léxico, Parser e PlusCal** | `tla-syntax`, `tla-pcal` | Lê módulos `.tla` e `.cfg`, traduz blocos PlusCal (`pcal.trans`) e confere o CRC do módulo gerado. |
| **2. Análise Semântica (SANY)** | `tla-sema` | Constrói a arena imutável de nós semânticos (`Sema`, indexada por `Nid`), resolve escopos, instâncias (`INSTANCE`) e níveis (`Constant`, `Variable`, `Action`, `Temporal`). |
| **3. Pré-Avaliação e Congelamento (`Resolved`)** | `tla-eval` | Avalia definições constantes uma única vez (`processConstantDefns`) e congela a tabela estática `Resolved` (`NodeInfo` por `Nid`), pré-resolvendo opcodes embutidos, slots de variáveis de estado, literais, constantes e IR de operadores puros. |
| **4. Representação de Valores e `Fp64`** | `tla-value`, `tla-intern` | Representa valores TLA+ em `16 bytes` (`enum Value`), normaliza conjuntos/registros/funções no lugar e calcula impressões digitais de `64 bits` pelo polinômio irredutível de Rabin (`Fp64`). |
| **5. Busca de Estados (BFS / DFID / Liveness)** | `tla-check` | Executa a busca em largura sequencial (`worker.rs`), em paralelo (`parallel.rs` + `pool.rs`), em profundidade iterativa (`dfid.rs`) ou verificação temporal por produto de tableau e componentes fortemente conexas (`liveness/`). |

---

## 3. O Que o `tlc-rs` Faz Diferente do TLC Original em Java

Embora produza exatamente os mesmos resultados, o `tlc-rs` substitui estruturas orientadas a objetos do Java (alocadas no heap da JVM e coletadas por GC) por estruturas orientadas a cache e registradores:

### 3.1 Execução Nativa AOT e Representação em `16 Bytes`
- **Sem JVM**: Binário nativo compilado antecipadamente (AOT). Em modelos pequenos de depuração diária (`DieHard`, 252 estados), termina em `0,065 s` contra `0,702 s` do jar (`10,8x` mais rápido).
- **`Value` em 2 registradores (`16 bytes`)**: Tipos frequentes — `Bool`, `Int`, `Str(Tok)`, `Interval` e `ModelValue` (`8 bytes` `Copy`: `val: Tok`, `index: u16`, `ty: u16`) — vivem diretamente nos `16 bytes` do `enum Value`, sem alocação no heap e sem ponteiros `Arc`.

### 3.2 Avaliador na Pilha (*Zero-Allocation Hot Paths*)
- **Pilha de ações `NextActs<'a>` (`Copy`, `32 B`)**: No Java, cada conjunção `/\` e cada `UNCHANGED <<...>>` durante `getNextStates` aloca nós `ActionItemList` no heap. No `tlc-rs`, `NextActs<'a>` encadeia fatias direto na pilha de chamadas com zero alocações no heap.
- **Quantificadores `\A` e `\E` sem `ContextEnumerator`**: Quantificadores de 1 e 2 variáveis (`\A x \in S`, `\E x \in S`, `\A x, y \in S`, `{e : x \in S}`) iteram diretamente sobre intervalos e conjuntos sem instanciar `ContextEnumerator` (que exigia 7 alocações `Vec`/`Box` por quantificador).
- **Avaliação por empréstimo (`eval_borrowed` + `select_ref`)**: Cadeias de leitura `f[p][q]`, `r.campo`, `=` e `\in` emprestam `&Value` diretamente do estado `s0`, do contexto `c` ou da tabela congelada `Resolved` sem clonar `Arc<FcnRcd>` intermediários.
- **`EXCEPT` direto em 1 e 2 níveis**: Atualizações `[f EXCEPT ![k] = v]` e `[f EXCEPT ![k1][k2] = v]` sobre funções enumeradas (`FcnRcd`) localizam o índice no domínio uma única vez e constroem a nova função sem alocar `Vec<Value>` para o caminho, sem criar `ValueExcept` e sem alocar `Context` para `@` quando a expressão direita não usa `@`.
- **Fingerprint de cadeias ASCII em blocos de 8 bytes (`Fp64::extend_ascii_str`)**: Nomes de campos de registros e cadeias ASCII empacotam o cabeçalho (`STRINGVALUE` + tamanho de 4 bytes) junto com os primeiros 3 caracteres num único passo de tabela de 8 bytes (`slice::<8>`), sem decodificação UTF-16 em duas passagens.
- **Fingerprint de estado sem alocação (`StateMut::fingerprint_plain`)**: Calcula o fingerprint iterando diretamente sobre `&self.values` sem alocar `Vec<Value>` temporário.

### 3.3 Isolamento Multi-Core e Estruturas Lock-Free
- **Isolamento de constantes por worker (`ToolInner::worker_copy`)**: Cada thread de busca recebe sua própria instância de `ToolInner` e cópias independentes (`unshared_copy`) dos valores constantes de `Resolved`, eliminando disputa atômica de `Arc` entre núcleos.
- **Divisão limitada de listas seladas (`SharedList`)**: Domínios de funções e nomes de campos de registros compartilhados via `EXCEPT` dividem a referência quando passam de `256` cópias ativas, usando um cache direto de 16 posições por thread para evitar invalidação de linha de cache L3 entre núcleos.
- **Tabela de fingerprints lock-free (`AtomicU64`) particionada por faixa**: Na busca paralela, os 64 fragmentos são particionados pelos 6 bits mais significativos (`fp >> 58`) em tabelas abertas `AtomicU64` sem `Mutex` no caminho quente (leitura pura `Relaxed` para estados já vistos e `CAS` para estados novos), e são ordenados em paralelo pelos próprios workers ao final da busca.
- **Filas locais por worker com *work-stealing***: Cada worker mantém sua própria fila local de estados e só recorre às filas vizinhas/compartilhadas quando esvazia seu lote local.
- **Reexecução determinística de falhas na thread principal (`fault::replay`)**: Quando qualquer worker encontra uma violação de invariante, propriedade de ação ou deadlock, ele registra a `Fault` e a thread principal reconstrói a mensagem, o traço e a pilha de chamadas com o código sequencial de 1 thread.

---

## 4. Como Garantimos a Equivalência de Resultado

1. **Identidade Matemática de `Fp64` e `UniqueString`**:
   - O gerador polinomial `Fp64` (`tla-value/src/fp64.rs`) usa exatamente a tabela de polinômios irredutíveis de `tlc2.util.FP64`. Passos largos de 4, 5 e 8 bytes (`slice::<N>`) são provados algebricamente e testados contra o passo byte a byte para todos os comprimentos e sementes.
   - A tabela de internação (`tla-intern`) preserva a numeração global sequencial (`Tok` a partir de 1) na exata ordem de carga dos módulos e do `.cfg`, garantindo que `ModelValue` e `StringValue` recebam os mesmos identificadores do jar.
2. **Invariância entre 1 Worker e N Workers**:
   - Com `-workers 1`, o binário executa exclusivamente o caminho sequencial de `worker.rs`, cuja saída normalizada é verificada por hash MD5 (`a5873b981361887050cf2b804d6c18a3` em `MCLamportMutex`).
   - Com `-workers N` (`N > 1`), o teste de integração `tla-cli/tests/pool.rs` executa as especificações de referência com `1, 2, 4, 8` workers e exige igualdade exata de código de saída, totais de estados, profundidade e comprimento do contraexemplo.
3. **As 12 Réguas Automatizadas (`cargo xtask`)**:
   - **Sem jar (contra goldens versionados em `golden/`)**: `check-check` (`267/267`), `eval-check` (`297/297`), `pcal-port` (`89/89`), `pcal-labels` (`93/93`), `pcal-ast-raw` (`89/89`), `pcal-gen` (`88/88`), `pcal-crc` (`10/10`).
   - **Contra o `tla2tools.jar` ao vivo**: `cli-check` (`295/295`, decisões `294/294`, dirigidos `87/0`), `liveness-check` (`27/27`), `help-check` (`242/242`), `limits-check` (`18/18`), `robust-check` (`699` casos, `0` diferenças, `0` panics).
