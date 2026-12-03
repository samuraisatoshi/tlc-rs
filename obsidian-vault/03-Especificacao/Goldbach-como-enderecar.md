# Goldbach: o que o tla-rs pode e não pode fazer

Contexto: o projeto Goldbach (github.com/michelyamagishi/Goldbach) une as conjecturas de Goldbach e dos primos gêmeos numa identidade de contagem, tautológica **condicionada a Goldbach** (o `p(k)` só existe se houver partição). A intuição do autor é que essa identidade abra um caminho para uma das duas conjecturas.

## O que verificação de modelo faz aqui

1. **Laboratório de lemas.** Cada lema candidato vira uma spec TLA+ com `.cfg`; o TLC (e o `tlc-rs`) procuram **contraexemplo** num intervalo finito. É o uso honesto: refutar rápido. Um contraexemplo de um lema é informação dura; a ausência até `N` não prova nada.
2. **Identidades e leis de conservação.** A identidade `π₂(n-5) = π(n-3) + π(n-5) + H(n) - n/2`, as fórmulas de `c₃`/`c₅`/`c₇` e a lei `C(n) = C(n-2k)` já estão formalizadas para faixas finitas; o verificador em C confirma até 10⁷ em 0,15 s. Isso elimina erro de fronteira/derivação, não a conjectura.
3. **Dados verificáveis.** Coeficientes do polinômio (OEIS A391043), `π`, `π₂`, `π₄`, `H(n)` — cada número publicado pode ser conferido por duas implementações independentes (C e TLC).
4. **Custo por construção.** Onde a identidade é circular, trocar a definição de `p(k)` (por exemplo, contar partições sem exigir a menor) muda o que se prova; o laboratório de lemas pode testar essas variantes.

## O que não faz

- **Não prova** Goldbach nem gêmeos. Verificação é finita; as conjecturas são sobre todos os inteiros. Uma prova exige argumento analítico (limites inferiores para `c_m(n)`), não exaustão.
- **Não substitui TLAPS**: prova de teoremas em TLA+ é outro ferramenta (e o `tlc-rs` é verificador de modelos, não provador).
- **Não decide** a intuição do autor: ela vira uma sequência de lemas testáveis, cada um com contraexemplo possível.

## Como o tla-rs evolui com isso

- Carga aritmética e de quantificadores é o ponto mais fraco do port (Goldbach `N=1000`: 3,2× a CPU do jar, com memória 200× menor). É uma classe de carga a mais no aceite da v2, junto com a busca.
- Specs do Goldbach viram fixtures reais no segundo corpus (`goldbach/spec/*`), ao lado de `tlaplus/Examples`.
- O verificador em C é a verdade de base independente; o TLC é o juiz formal; o `tlc-rs` é o port a confirmar contra o jar.

## Próximos artefatos

- Specs de lemas candidatos (ex.: monotonicidade de `c₃`, limites de `c_m`, a lei de conservação generalizada) e um gerador de faixas.
- Tabela de resultados no vault: lema, faixa testada, contraexemplo (se houver), ferramenta.
- Nada disso promete a prova; o critério de sucesso é **refutar ou sustentar** cada lema até a faixa acordada.

