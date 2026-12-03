# Plano da v2: motor Rust-native com L1+L2+L3+L4

> **Números históricos.** Os resultados de régua citados neste documento são da data de cada registro (o card ou a rodada que mediu). A tabela vigente é [[Estado-do-Projeto]] (medida em 2026-11-29).

Objetivo: substituir o TLC **por inteiro** — não só em segurança — com um motor desenhado como Rust, mantendo a paridade byte a byte e a memória uma ordem de grandeza menor. A v1 (port, L1+L2) fica congelada como **oráculo diferencial**: ela já é verificada contra o jar e serve de régua para a v2.

## Premissas de desenho

- Representação de estados e valores em arena/SoA; nenhum `Rc`/`RefCell` no caminho quente; despacho monomorfizado ou por tabela; impressão digital e comparação por empréstimo (zero-copy).
- A ordem de internação e a função de impressão digital **não mudam** (os dumps comparam as duas).
- Determinismo por contrato: a busca com N fios só entra depois da representação nova e precisa provar a mesma saída de um fio (merge ordenado das fronteiras).
- D9 (sem crates externas) continua; qualquer exceção é decisão nova com justificativa.
- A paridade é o contrato: `check-check` 274/274, `cli-check` 209/209 e 253 decisões, `eval-check` 300/306 com as mesmas 6, `help-check` 242/0, suíte e `clippy -D warnings`; mais o segundo corpus (`golden/examples/`) e o `oracle-verify`.

## Etapas

| etapa | entrega | aceite |
|---|---|---|
| **v2.0** | motor novo com L1+L2 (mesmas recusas) | todas as réguas da v1 + paridade contra o port como oráculo diferencial; CPU ≤ baseline do port por classe de carga; memória ≤ port |
| **v2.1** | L3: liveness e fairness (card 009) | veredito e traço de contraexemplo iguais ao jar nas specs de liveness; as que só comparam veredito continuam marcadas |
| **v2.2** | L4: PlusCal (card 010) | módulo gerado igual ao do oráculo; erros com posição e mensagem iguais |
| **v2.3** | opções restantes (card 018) | cada opção aceita/recusada como o jar; disco/checkpoint conforme o card |
| **v2.4** | busca determinística com N fios | mesma saída e mesma ordem de um fio em todas as specs; parede comparada com o jar em igualdade de núcleos |

## Metas de desempenho por classe (baseline 2026-11-16)

- Busca dominada por avaliação (UploadPipeline): CPU ≤ 1,0× o port (hoje o port é 1,38× o jar sem PGO; com PGO ~1,1×).
- Carga aritmética/quantificadores (Goldbach `N=1000`): hoje 3,2× a CPU do jar; alvo ≤ 1,0×, com caminho próprio para inteiros e filtros de conjunto.
- Memória: ≤ o port (já ~0,10× o jar).

## Riscos e mitigação

- **Mudar representação e semântica no mesmo passo** → etapas separadas; a v2.0 não adiciona feature nenhuma.
- **Ordem/impressão digital** → o port roda em paralelo e diverge primeiro; qualquer divergência é defeito da v2, não do oráculo.
- **Custo da reescrita** → entrega incremental por etapa, cada uma com as réguas completas; sem estimativa antes do spike da v2.0.
- **Plataforma** → Linux/Windows entram no aceite da v2.0 (a v1 só mediu macOS).

## Fora de escopo

TLATeX, modo distribuído, JMX, envio de e-mail, integração com o ASB (D26) e qualquer mudança de formato de saída.

