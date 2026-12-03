# CD-TLARS-076: linha de base e paralelismo real dos `-workers`

## Problema

O port reproduz a **saída** do jar para N workers (card 064: os N-1 estados em voo saem da fila no
resumo), mas a busca é sequencial: `grep -rn 'std::thread::spawn\|rayon' tla-check/src` devolve 0, e
`CPU/parede` mede 0,99 em todas as células abaixo. O jar usa N fios de verdade. Antes de mexer, é
preciso saber quanto custa o fio único e quanto o jar ganha com N.

## Como se mediu (T01)

Régua versionada: `xtask/generators/perf_parallel.py`. Protocolo, porque a máquina **não** está
ociosa (há build de Android de outra sessão, além de `mds_stores`, `BTLEServer` e `go`):

- **CPU (user+sys) é a métrica primária**; parede é secundária. Tempo de CPU não conta o tempo em
  que o processo foi desescalonado, então resiste ao co-inquilino.
- **A/B intercalado na mesma janela**: cada repetição roda `jar, port, port, jar`. Os dois lados
  sofrem a mesma interferência e cada um aparece duas vezes.
- **5 repetições por célula**; sai mediana, mínimo e dispersão (máximo − mínimo) das duas métricas.
  O mínimo é a melhor estimativa sem interferência.
- **Carga registrada por rodada**: `uptime` antes e depois de cada execução e os cinco processos que
  mais consomem CPU no começo e no fim da célula.
- **Piso de ruído por célula**: a dispersão entre as duas execuções do **mesmo** binário dentro da
  mesma repetição. A célula só publica diferença se ela passar de duas vezes esse piso.
- `-metadir` recriado a cada rodada; especificação copiada para um diretório temporário; jar e port
  alternados no mesmo diretório.

Cargas: três gargalos distintos, cada uma entre 10 s e 30 s por execução com um worker.

| carga | o que estressa | tamanho | procedência |
|---|---|---|---|
| `MCLamportMutex` (N=3) | conjunto de vistas + fila | 2,73 M gerados / 724.274 distintos, prof. 61 | exemplo do jar (`benchmark/`, fora do histórico) |
| `UploadPipeline` (4 uploads) | invariante por sucessor | 3,01 M gerados / 608.256 distintos, prof. 53 | `xtask/bench-fixtures` (versionado) |
| `Goldbach` (N=600) | avaliação aritmética | 177 mil gerados / 6.945 distintos, prof. 298 | `benchmark/goldbach` + config gerada pela régua |

`Goldbach` com `N=1000` (a carga do spike de outubro) leva 113 s no port: longa demais para uma
rodada com co-inquilino. `N=600` fica em 19 s e é a mesma carga, só menor.

## A tabela (5 repetições, 2026-11-30, 12 núcleos, carga 3,9..31,9 conforme a célula)

CPU em segundos (mediana, mínimo e dispersão); parede em segundos (idem). `distintos` e `prof` são
o que os dois lados imprimiram.

| carga | w | motor | CPU s (med/min/disp) | parede s (med/min/disp) | RSS MB | CPU/parede | distintos | prof | veredito |
|---|---|---|---|---|---|---|---|---|---|
| MCLamportMutex | 1 | jar | 17,17 (16,88/1,24) | 12,14 (11,86/2,41) | 993 | 1,41 | 724274 | 61 | igual |
| MCLamportMutex | 1 | port | 23,33 (22,97/1,95) | 23,46 (23,03/8,88) | 105 | 0,99 | 724274 | 61 | igual |
| | | *piso CPU 2,8% parede 3,7% — port/jar CPU **1,36x** parede **1,93x*** | | | | | | | |
| MCLamportMutex | 4 | jar | 19,50 (18,85/3,46) | 4,56 (4,33/4,08) | 1738 | 4,28 | 724274 | 61 | igual |
| MCLamportMutex | 4 | port | 23,49 (23,24/0,93) | 23,61 (23,30/2,27) | 106 | 0,99 | 724274 | 61 | igual |
| | | *piso CPU 0,9% parede 0,9% — port/jar CPU **1,20x** parede **5,18x*** | | | | | | | |
| MCLamportMutex | 12 | jar | 26,83 (25,47/2,23) | 5,10 (4,78/12,71) | 1702 | 5,26 | 724274 | 61 | igual |
| MCLamportMutex | 12 | port | 23,66 (23,39/2,87) | 23,80 (23,44/19,06) | 109 | 0,99 | 724274 | 61 | igual |
| | | *piso CPU 2,6% parede 14,1% — port/jar CPU **0,88x** parede **4,67x*** | | | | | | | |
| UploadPipeline | 1 | jar | 11,91 (11,73/0,30) | 8,86 (8,69/0,31) | 877 | 1,34 | 608256 | 53 | igual |
| UploadPipeline | 1 | port | 16,61 (16,08/0,63) | 16,69 (16,36/0,43) | 75 | 1,00 | 608256 | 53 | igual |
| | | *piso CPU 0,5% parede 0,4% — port/jar CPU **1,39x** parede **1,88x*** | | | | | | | |
| UploadPipeline | 4 | jar | 13,61 (13,06/3,83) | 3,60 (3,36/5,81) | 1390 | 3,78 | 608256 | 53 | igual |
| UploadPipeline | 4 | port | 16,73 (16,57/0,50) | 16,86 (16,61/1,17) | 74 | 0,99 | 608256 | 53 | igual |
| | | *piso CPU 1,7% parede 4,1% — port/jar CPU **1,23x** parede **4,68x*** | | | | | | | |
| UploadPipeline | 12 | jar | 18,59 (17,85/2,19) | 5,95 (3,79/5,16) | 1393 | 3,12 | 608256 | 53 | igual |
| UploadPipeline | 12 | port | 17,37 (15,93/2,44) | 19,89 (15,98/10,01) | 75 | 0,87 | 608256 | 53 | igual |
| | | *piso CPU 3,3% parede 9,2% — port/jar CPU **0,93x** parede **3,34x*** | | | | | | | |
| Goldbach | 1 | jar | 22,26 (21,86/2,99) | 21,43 (21,02/12,95) | 835 | 1,04 | 6945 | 298 | igual |
| Goldbach | 1 | port | 19,14 (18,86/1,64) | 19,42 (18,91/8,02) | 9 | 0,99 | 6945 | 298 | igual |
| | | *piso CPU 0,7% parede 3,0% — port/jar CPU **0,86x** parede **0,91x*** | | | | | | | |
| Goldbach | 4 | jar | 22,80 (22,39/1,18) | 6,13 (6,00/1,23) | 1235 | 3,72 | 6945 | 298 | igual |
| Goldbach | 4 | port | 19,13 (18,76/0,70) | 19,21 (18,81/2,17) | 9 | 1,00 | 6945 | 298 | igual |
| | | *piso CPU 1,3% parede 4,9% — port/jar CPU **0,84x** parede **3,13x*** | | | | | | | |
| Goldbach | 12 | jar | 27,81 (27,08/2,70) | 3,94 (3,61/3,54) | 1318 | 7,05 | 6945 | 298 | igual |
| Goldbach | 12 | port | 19,19 (18,87/2,27) | 19,88 (18,98/10,78) | 9 | 0,97 | 6945 | 298 | igual |
| | | *piso CPU 2,1% parede 8,3% — port/jar CPU **0,69x** parede **5,04x*** | | | | | | | |

### Ganho do próprio jar (a referência a bater)

| carga | jar parede 1 → 4 → 12 | port parede 1 → 4 → 12 | CPU do jar com N (extracusto) |
|---|---|---|---|
| MCLamportMutex | 12,14 → 4,56 (**2,66x**) → 5,10 (**2,38x**) | 23,46 → 23,61 (0,99x) → 23,80 (0,99x) | 17,17 → 19,50 (+14%) → 26,83 (+56%) |
| UploadPipeline | 8,86 → 3,60 (**2,46x**) → 5,95 (**1,49x**) | 16,69 → 16,86 (0,99x) → 19,89 (0,84x) | 11,91 → 13,61 (+14%) → 18,59 (+56%) |
| Goldbach | 21,43 → 6,13 (**3,50x**) → 3,94 (**5,44x**) | 19,42 → 19,21 (1,01x) → 19,88 (0,98x) | 22,26 → 22,80 (+2%) → 27,81 (+25%) |

### Piso de ruído e mensurabilidade

Piso de CPU por célula: **0,5% a 3,3%**. Piso de parede: **0,4% a 14,1%** (o maior é o `w=12` do
MCLamportMutex, quando a carga da máquina chegou a 31,9). Toda diferença jar x port publicada acima
passa de **duas vezes** o piso da sua célula, na métrica que ela usa: **todas as 9 células são
mensuráveis**, e nenhuma conclusão abaixo depende de uma diferença menor que o ruído.

Onde o piso aperta é a comparação **entre células** de `w` diferente (as janelas de tempo são
outras): as razões 1→4→12 da tabela de ganho têm ruído de ~1,4x o piso de uma célula. As duas
conclusões que usam essas razões (saturação do jar em 4 fios; o port não escala) têm efeito de 2,4x
a 5,4x, muito acima disso. A exceção é `UploadPipeline w=12`, cujo mínimo (3,79) é melhor que o do
`w=4` (3,36 + dispersão 5,81): nessa carga o `w=12` do jar é **indistinguível** do `w=4`, e é assim
que está reportado.

## Onde o port perde

1. **Em `w=1`, CPU: 1,36x e 1,39x** nas duas cargas de grafo, e **0,86x no Goldbach** (o port usa
   *menos* CPU que o jar na carga aritmética). O custo por estado do port não é uniforme: ele perde
   onde há estado e impressão digital por sucessor e ganha onde há aritmética.
2. **Em `w>1`, parede: 3,3x a 5,2x**, porque `CPU/parede` fica em **0,99** em toda célula: o port
   usa exatamente um núcleo, qualquer que seja o `-workers`. Esse é o fio único do título.
3. **O jar não escala em linha reta**: nas duas cargas de grafo, 12 fios são *piores* que 4
   (MCLamport 4,56 → 5,10; Upload 3,60 → 5,95 com dispersão alta), e o CPU dele sobe 56% de `w=1`
   para `w=12`. `CPU/parede` de 5,26 em 12 núcleos significa que mais da metade do tempo os fios
   estão **bloqueados**, não calculando. O Goldbach, que tem 6.945 estados distintos e quase nenhum
   estado compartilhado, chega a 7,05 e continua ganhando até 12.
   Leitura: as estruturas que crescem com o grafo (conjunto de impressões digitais + fila + traço)
   saturam por volta de 4 fios; a carga aritmética não satura. **É indicador, não causa provada** —
   provar exige instrumentar o jar (`FPSet.put` e `sDequeue` sob contenção), o que este card não fez.
4. **Memória**: 105/75/9 MB contra 993/877/835 MB do jar em `w=1` (7,9x a 93x menos), e o port não
   cresce com N.

## Quanto o paralelismo pode render (teto medido, não prometido)

Com o CPU do port fixo (23,33 s no MCLamportMutex) e escalonamento **perfeito**:

- `w=4`: parede = 23,33/4 = **5,83 s** contra **4,56 s** do jar → **ainda 1,28x atrás**. Com 4 fios,
  paralelismo sozinho **não alcança** o jar; precisa também baixar ~28% do custo por estado.
- `w=12`: com a eficiência que o jar de fato atinge (5,26 núcleos), o port fica em 23,33/5,26 =
  **4,43 s** contra 5,10 s → **1,15x à frente**. Com escalonamento perfeito (12 núcleos), 1,94 s.

Ou seja: o ganho do paralelismo **cresce com N** e a conta só fecha em `w=12`, desde que o conjunto
de impressões digitais e a fila não saturem — que é exatamente onde o jar satura. Consequência para
a prioridade: reduzir o custo por estado continua sendo o primeiro item (ele multiplica tudo), e a
busca com N fios é o que transforma 23,8 s em ~4,4 s quando o ASB pedir `-workers 12`.

## Desenho da busca com N fios (T02, não implementado neste card)

### O que o jar faz (fonte do jar)

- `ModelChecker.java:79-83`: N `Worker` nascem no começo; `startWorkers` (`:911-923`) chama
  `theFPSet.incWorkers(N)` e dá `start()` em cada um.
- `Worker.run` (`Worker.java:77-120`): laço `sDequeue` → `getNextStates` → `outDegree.addSample` →
  liveness. Cada worker tem o **seu** grau de saída (`outDegree` é criado no construtor, `:68`) e o
  **seu** arquivo de traço (`this.raf`, com `TLCTrace.addWorker`); a fila, o FPSet e o escritor de
  estados são compartilhados.
- `StateQueue.sEnqueue`/`sDequeue` (`StateQueue.java:74-120`): **um monitor só** na fila inteira, e
  a fila em memória (`MemStateQueue`, `:40-70`) guarda **referências** a `TLCState`, não bytes.
- Estado corrente por fio: `IdThread.currentState` é `ThreadLocal` (`util/IdThread.java:12`), e
  `TLCGet`/`TLCSet` leem `IdThread.localValues`. O port **já tem** o equivalente
  (`tla_eval::modules::set_current_state`, `checker_view`).
- Nomes internados: **um** `InternTable` global, e `put` inteiro dentro de
  `synchronized (InternTable.class)` (`util/InternTable.java:127`).

### O que impede o port hoje

1. **`Value` não é `Send`**: `tla-value/src/value.rs:27` tem variedades com `Rc<...>` (`Set`,
   `Tuple`, `Record`, `Fcn`, `Cup`, `Cap`, `Diff`, `Union`, `Subset`, `SetOfFcns`, `SetOfRcds`,
   `SetOfTuples`, `Ext(Rc<Box<dyn ExtValue>>)`). `State::Mut(Rc<StateMut>)`
   (`tla-eval/src/state.rs:198`) e `StateMut { values: RefCell<Vec<Option<Value>>> }` (`:19-21`)
   fecham o caminho. Contagem: **478 sítios de `Rc`** (`tla-value` 152, `tla-eval` 173,
   `tla-check` 129, `tla-sema` 19, `tla-msg` 5) e **117 de `RefCell`/`Cell`** (46 + 59 + 9 + 3).
2. **`Tool` compartilhado com interiores mutáveis** (`tool.spec.borrow()`, caches, tabelas de
   resolução) e `Rc<Tool>` no `Checker` e em cada `NextAdapter`.
3. **Interner por thread**: `tla-intern/src/lib.rs:41` é `thread_local!`, e o próprio fonte diz que
   o `tok` é comportamento (decisão D20). Dois fios criariam números diferentes para o mesmo texto
   → impressões digitais de cadeias diferentes entre fios → FPSet inconsistente e veredito errado.
   **É bloqueio duro, não otimização.**
4. **Leitura compartilhada no caminho quente**: `trace.record(loc)` por estado expandido
   (`checker/worker.rs:56-57`), `fps.put` por sucessor, `queue.enqueue` por estado novo,
   `publish()` por estado e por sucessor.

### Desenho em cinco partes

**A. Estado que viaja, congelado.** O sucessor nasce num `StateMut` de trabalho (thread-local,
`RefCell` fica) e é **congelado** ao entrar na fila: `SharedState = Arc<[Option<Value>]>`. Fila,
traço e estado corrente do `TLCGet` guardam `Arc<SharedState>`, imutável e `Sync` sem trava. É o
mesmo desenho do `TLCStateMut` do jar: o estado publicado não é mutado, a cópia de trabalho é
privada.

**B. `Rc` → `Arc` em `tla-value`/`tla-eval`.** Troca mecânica, com dois cuidados:
- `ExtValue` passa a exigir `Send + Sync`; os `RefCell` de memoização (`LazyValue`,
  `FcnLambdaValue`, `OpLambdaValue`, `SetPredValue`) viram `OnceLock` (valor imutável depois da
  primeira conta) ou `Mutex` onde há escrita depois da leitura.
- Os `RefCell` **por fio** (contexto, pilha de chamadas, `StateMut` de trabalho, `TLCSet` local)
  ficam como estão: já são thread-local, como o `IdThread` do jar.
- Custo esperado em `w=1`: ~3-6% de CPU, porque o perfil da `UploadPipeline` ([[v2.0-spike]]) põe
  ~6,3% em `Value::clone`, ~5% em drops e ~3% em `Rc<Item>`, e a contagem atômica custa ~1,5x nesse
  pedaço. Contra o limiar de 3% do `perf_ruler.py`, é a decisão mais arriscada do card.

**C. Estruturas compartilhadas, uma trava por estrutura.**
- FPSet: **particionado** por `fp & (P-1)` em P `Mutex` (P = núcleos), não um `Mutex` global — com
  um só, o port saturaria antes do jar (que satura em 4).
- Fila: `Mutex<StateQueue<Entry>>` + `Condvar` para o `sDequeue` bloqueante do jar.
- Traço: `Mutex<TraceLog>`, ou um `TraceLog` por worker com blocos de posição reservados por
  `fetch_add` (é o que o jar faz com um arquivo por worker).
- `outDegree`: por worker, somado no fim (`Worker.java:68`).
- `generated`, `unseen_successors`, `run_max_level`: `AtomicU64`/`AtomicU32`; `distinct` sai do
  `fps.len()`, como o `TLCGet("distinct")` do jar.

**D. Interner global.** `static GLOBAL: RwLock<Table>` com um cache `thread_local` de leitura
(texto → `Tok`) para o caminho quente (`with_text`) não pegar o lock; `intern` pega o lock de
escrita só na primeira vez de cada texto — o equivalente ao `synchronized` do jar. Com `-workers 1`
a sequência de internações não muda (o cache de leitura não cria `Tok`), e o dump de
`tla-intern::snapshot` prova isso contra o jar.

**E. Parada.** Contador de workers ativos + fila vazia (o `setDone`/`notify` do jar); código do
primeiro erro num `AtomicI32`, com o traço impresso pelo worker que parou.

### O que fica igual em `-workers 1`

O caminho de um fio continua o de hoje: fila, traço, FPSet, `publish`, ordem de geração e ordem da
fila; nada de `spawn`, nada de trava nova no caminho. As 11 réguas são a prova: check 267/267, eval
297/297 + 1, cli 295/295 + 87/0, as 5 de PlusCal, robust-check 693 com 0 diferenças, limits-check 18.

### Plano de medição da T02

1. `perf_ruler.py` em `-workers 1` antes e depois, nas 5 cargas versionadas: o `Rc`→`Arc` não pode
   custar mais de 3%.
2. `perf_parallel.py` (esta régua) com 5 repetições: a meta em `w=12` é parede ≤ 4,43 s no
   MCLamportMutex (a eficiência do jar, 5,26 núcleos) e `port/jar` ≤ 1,0.
3. `-workers 1` byte-idêntico nas 11 réguas; `N>1` igual em veredito + distintos + profundidade,
   com 5 repetições (é o critério que esta régua já aplica, e as 9 células acima já dão `igual`
   para o port sequencial).

### Alternativa mais forte: N fios com saída idêntica (o que o card 031 prometeu)

O [[CD-TLARS-031-refactor-pure-rust]] promete "a busca determinística com N fios por merge ordenado
das fronteiras, com a mesma saída de um fio". Isso é **mais forte** que o critério deste card (que
aceita veredito + totais + profundidade, como o jar em N>1), e é possível porque o port já tem um
identificador global por estado: a posição no traço (`Entry.loc`, o índice de
`TraceLog::write_successor`). O desenho:

1. A busca vira **síncrona por nível** (fronteira): a fila deixa de ser FIFO global e vira a lista
   ordenada da fronteira atual.
2. N workers expandem a fronteira em paralelo; cada um recebe um `loc` e devolve os sucessores com
   `(fingerprint, ordem dentro do estado)`. Nada de escrita compartilhada na fase de expansão.
3. O merge, num fio só, percorre os resultados **na ordem dos `loc`** e, para cada sucessor novo (na
   ordem de geração dentro do estado, que é a ordem de hoje), consulta o FPSet e atribui a posição
   do traço. A fila do próximo nível sai na mesma ordem que a de um fio.
4. O `publish` (diameter, distinct, queue) é feito no merge, não por worker.

Custo: uma barreira por nível (o grafo do MCLamportMutex tem profundidade 61, então 61 barreiras —
não é muito), e a fase de merge é serial (só consulta o FPSet e atribui posições, sem avaliar nada).
Ganho: as 11 réguas continuariam byte a byte **também com N>1**, e o determinismo não depende de
travar a fila.

O que continua valendo do desenho acima: A (estado congelado), B (`Rc`→`Arc`, porque os sucessores
de um worker viajam para o merge em outro fio), D (interner global, porque duas expansões
concorrentes internam cadeias novas) e E (parada). O que muda: C, porque a fila deixa de precisar de
`Condvar` e o traço passa a ser escrito só no merge.

Qual dos dois entra é decisão do card da implementação, com o número na mão: o desenho do jar
(N>1 não determinístico, critério de veredito) é mais simples e escala sem barreira; o do 031 é
byte-idêntico e paga a barreira. Esta régua mede os dois do mesmo jeito.

## Fronteiras

Dentro: a régua, a linha de base e a busca com N fios.
Fora: `-simulate` paralelo, `-dfid` com N>1 (o jar recusa, e o port copia a recusa), a fila em
disco do `-distributed`, e qualquer mudança de saída com um worker.

## Perguntas difíceis

- **Por que não dá "só o spawn":** porque `Value: !Send`. Um `spawn` sem A+B não compila; forçar
  com `unsafe impl Send` seria dois fios clonando o mesmo `Rc` (corrupção de memória).
- **A troca `Rc`→`Arc` compensa?** Custa ~3-6% em `w=1` e rende 4,4 s contra 23,8 s em `w=12`. Como
  o ASB chama sem `-workers`, o custo em um fio é o que decide; a alternativa (alias por feature,
  `Rc` em 1 fio e `Arc` em N) tem dois caminhos e risco de divergência — decidir com o
  `perf_ruler.py`, não por intuição.
- **A saturação de 4 fios é do FPSet?** É o indicador (`CPU/parede` 5,26 em 12 núcleos, e 12 fios
  piores que 4). Provar exige instrumentar o jar; até lá é hipótese com sinal forte.
