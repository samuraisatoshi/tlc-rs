# CD-TLARS-031: refactor pure Rust (v2)

## Problema

O `tlc-rs` foi portado do TLC com a estrutura do original para chegar a paridade byte a byte (cards 005 e 006): interpretador sobre o grafo, `Rc`/`RefCell`, `Value` em enum dinâmico, contexto em lista encadeada, despacho por nó, cópias de valor. Isso foi o caminho certo para provar a paridade, mas deixa desempenho na mesa: depois de 11% de ganho incremental (card 025, 2026-11-16), o binário ainda gasta 1,38 vez a CPU do jar sem PGO e 1,86 vez a parede, porque o jar sobrepõe threads de JIT e de coleta ao trabalho e o nosso busca em um fio. A comparação de parede em um fio mede a diferença de threads, não a qualidade do código; a de CPU mede trabalho real e ainda está 10 a 15% acima do jar com PGO.

## Valor

Uma versão desenhada como Rust — arena/SoA, sem `Rc` no caminho quente, despacho monomorfizado, impressão digital por empréstimo e busca determinística com N fios — fecha a diferença de CPU e permite comparar parede em igualdade de núcleos, mantendo a saída, o código de saída, a ordem dos estados e a tabela de nomes internados do port. O ASB deixa de ter razão prática para o jar também em tempo, e a memória continua uma ordem de grandeza menor.

## Fronteiras

- Dentro: redesenho da representação de estados e valores (arena/SoA), do caminho de avaliação (sem `Rc`/`RefCell` por nó, despacho monomorfizado ou tabela), da impressão digital e da comparação (por empréstimo), e a busca determinística com N fios por merge ordenado das fronteiras (revendo a D20), com a mesma saída de um fio.
- Fora: mudar a saída, o código de saída, a ordem de geração dos estados ou a tabela de nomes internados; integração com o ASB (D26); crates externas (D9) — se alguma passar a ser necessária, é decisão nova com justificativa.
- Risco: a paridade é o contrato; cada etapa precisa passar `check-check`, `cli-check`, `eval-check`, `help-check`, os lotes sorteados e a suíte antes da seguinte. A busca com vários fios só entra depois da representação nova e precisa provar a mesma saída de um fio.

## Dependências

- `CD-TLARS-025` (a régua `perf_ruler.py`, o PGO, o perfil e o baseline de 2026-11-16: CPU 1,38 sem PGO, memória 0,10).
- `CD-TLARS-030` (descartado; o plano incremental está em [[CD-TLARS-030-avaliador-resolvido-uma-vez]] e serve de inventário do que já foi tentado).
- Jar pinado e corpus `test-model` para a conferência de paridade.

