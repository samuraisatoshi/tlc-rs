# Confirmação da v1 (L1+L2)

> **Números históricos.** Os resultados de régua citados neste documento são da data de cada registro (o card ou a rodada que mediu). A tabela vigente é [[Estado-do-Projeto]] (medida em 2026-11-29).

Data: 2026-11-16. Escopo declarado: **L1 (parser e análise semântica) + L2 (avaliador, busca de segurança e CLI)**. L3 (liveness/fairness) e L4 (PlusCal) ficam fora da v1 e são **recusados por escrito** (código 2, sem a frase de sucesso).

## Evidência

| camada | evidência | estado |
|---|---|---|
| L1 | 393 specs, 307 `.cfg`, 10 módulos padrão, 601 fixtures, ~71,5 mil specs quebradas, 177 mil variantes | iguais ao jar |
| L2 avaliador | `eval-check` 300 de 306 (as mesmas 6: 5 PlusCal + `UserModuleOverride`) | estável |
| L2 busca | `check-check` 274 de 274 (as 32 fora da régua são liveness, espaço infinito e classe Java) | igual |
| L2 CLI | `cli-check` 209 de 209, 253 decisões do ASB, 60 casos dirigidos, 10 de ajuda | igual |
| L2 ajuda | `help-check` 242 pedidos, 0 problemas | igual |
| segundo corpus | `tlaplus/Examples`, onda oficial de 25 specs com o comparador do projeto | **18 de 18 comparados iguais**, 0 diferentes; manifesto em `golden/examples/` |
| exercício externo | Goldbach: enumeração `N=100` e `N=1000` (593.467/16.348) e identidade `N=100`/`N=200` | paridade exata; a identidade ainda foi conferida até 10⁷ pelo verificador em C |
| harness | revisão independente (`gpt-oss:120b`, sessão/modelo distintos, read-only): 1 achado defensivo corrigido com teste, 6 refutados com motivo, 1 desconhecido baixo | confiável no escopo |
| reprodutibilidade | manifesto de 6 colunas + `oracle-verify` (`--run` ou `--jar`), falhando no primeiro id divergente | implementado (card 012) |

## O que é recusado (não é divergência)

- Propriedades temporais (`PROPERTY`, liveness, `WF`/`SF`) → card 009.
- PlusCal → card 010.
- Opções restantes do TLC e modo de disco/checkpoint → card 018.
- `RandomSetOfSubsets`, `RandomSubsetSet` e classes Java do usuário → recusa explícita.

Em todos esses casos o binário **não imprime a frase de sucesso** e sai com código 2; nenhum falso positivo é possível.

## Limites da evidência

1. Segundo corpus em **onda parcial** (25 de 206 pares), ordem de id, timeout de 60 s; 3 specs excluídas por timeout do jar e 1 por saída instável do próprio jar.
2. Plataforma medida: **macOS aarch64**. Linux e Windows não foram medidos.
3. As 6 divergências conhecidas do avaliador (5 PlusCal + classe Java) permanecem e estão documentadas.
4. A paridade é comparada com `-workers 1` e `-fp 0 -seed 1`; com vários workers a ordem varia por contrato.
5. Desempenho: **não** é paridade com o jar; o baseline do port foi aceito na D31 (CPU ~1,1–1,15× com PGO, parede ~1,86×, memória ~0,10×).

## Veredito

A v1 está **confirmada no escopo L1+L2** com as condições acima: para uma spec que não use liveness, PlusCal, opções não suportadas ou classes Java, o `tlc-rs` reproduz a saída normalizada e o código de saída do jar nos dois corpus e no exercício externo, e recusa o resto explicitamente. Ela **não** é um substituto do TLC completo enquanto L3/L4 não forem implementados.

Para reproduzir: `xtask oracle-verify --manifest golden/<arquivo>.tsv --run <rodada>` (ou `--jar <jar>`), com o manifesto de 6 colunas.




**Aceite do dono (2026-11-16):** a amostra oficial de 25 specs do segundo corpus foi aceita como evidência; a v1 fica confirmada no escopo L1+L2 com os limites acima. O restante (liveness, PlusCal, opções e busca com N fios) é a v2.