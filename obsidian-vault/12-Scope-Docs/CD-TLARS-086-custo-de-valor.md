# CD-TLARS-086: o clone de Value e o caminho de cadeia da impressão digital

Card CD-TLARS-086, cardtask T01, sprint SP-TLARS-067. Branch `perf/CD-TLARS-086-value`.
Esta nota registra o perfil no HEAD (v0.1.12), duas mudanças e o A/B de cada uma.

## Problema

Com um worker o port usa 1.35x a CPU do jar no MCLamportMutex. O card pede uma ou duas
mudanças sobre o custo de `Value`: clone (11.7%) mais `drop_glue<Value>` (9.1%) são 20.8%
do tempo da thread de busca.

## Perfil no HEAD (`main` `15117ac`, MCLamportMutex, N=3, 2.72 M gerados / 724274 distintos, prof 61)

Build com símbolos e `sample` na thread de busca:

```sh
CARGO_PROFILE_RELEASE_DEBUG=true cargo build --release -p tla-cli
./tlc-rs-prof -workers 1 -fp 0 -seed 1 -metadir states -config MCLamportMutex.cfg MCLamportMutex.tla &
/usr/bin/sample <pid da thread de busca> 15 -file sample.txt
```

`sample` pegou 10541 amostras da thread de busca; 10672 da thread principal estão em
`__ulock_wait` (`pthread_join`). A fração é das 10541.

| entidade (tempo próprio) | amostras | fração | card (v0.1.9) |
|---|---|---|---|
| `eval_impl` + `eval` | 1996 | 23.9% | 23.4% |
| `fingerprint_unguarded` | 964 | 11.5% | 11.6% |
| `<Value as Clone>::clone` | 906 | 10.8% | 11.7% |
| `apply::select_one` | 717 | 8.6% | 8.8% |
| `drop_glue<Value>` (2 crates) | 731 | 8.75% | 9.1% |
| `equals_unguarded` | 483 | 5.8% | 6.0% |
| `lookup` + `lookup_in_state` | 516 | 4.7% | 6.3% |
| `extend_string_value` | 256 | 3.1% | 2.8% |
| `_tlv_get_addr` | 252 | 3.0% | 5.1% |
| `apply_op_value` | 219 | 2.6% | 3.6% |

As frações do card não se moveram (diferença dentro do ruído). Medido no perfil: 24.09 s
parede, 22.32 s usuário, 0.07 s sistema.

Quem chama `clone` (950 amostras nas pilhas): `apply.rs:126` (o `select_one` do jar, 284;
fora do escopo), `eval.rs:55` (95, temporários difusos), `fingerprint.rs:85/97/98` (171,
o alvo da mudança 1), `lookup.rs:32/66` (91), `set_of_fcns.rs:94` (41), `compare.rs` (42),
`next.rs:42` (25, `actions.clone()`).

Achado que muda o plano do card: o custo de `extend_string_value` (3.1%) é o laço
`encode_utf16`, não o TLS. `_tlv_get_addr` no caminho de cadeia dá 3 amostras; as 252 se
espalham em `callstack`, `context` e `Rc`. Remover o `with_text` não paga.

## Mudança 1 — ler o elemento no lugar (tomada)

`record.value_at(i).fingerprint(...)` e `fcn.value_at(i)/domain_at(i).fingerprint(...)`
clonavam o elemento de registro/função só para ler. `Record::with_value`,
`FcnRcd::with_value` e `FcnRcd::with_domain` leem o elemento sob o mesmo empréstimo do
`RefCell`, com a mesma mensagem de erro do caminho antigo (`npe`).

## A/B da mudança 1 (5 repetições, `jar, base, novo, novo, base, jar`)

```sh
python3 xtask/generators/perf_parallel.py --only MCLamportMutex --workers 1 --runs 5 \
  --baseline tlc-rs-base --binary tlc-rs-v1 --allow-load --json ab-v1.json
```

| motor | CPU s (mediana / mínimo / dispersão) | parede s (mediana / mínimo) | RSS MB |
|---|---|---|---|
| jar | 16.88 / 16.59 / 0.41 | 11.91 / 11.72 | 995 |
| base (HEAD) | 22.27 / 22.09 / 0.26 | 22.36 / 22.22 | 110 |
| novo | 22.10 / 21.88 / 0.33 | 22.18 / 21.91 | 110 |

- Carga da janela: 3.0 a 7.3 em 12 núcleos. Intrusos: BTLEServer 98.5%, opencode 15.6%.
- Piso da célula (duas execuções do mesmo binário): CPU 0.36%, parede 0.6%.
- **A/B novo/base: CPU 0.992x pela mediana, 0.990x pelo mínimo (−0.8% / −1.0%).** Acima de
  2x o piso: medível.
- port/jar: CPU 1.31x (era 1.35x); distintos 724274 e prof 61 iguais; texto normalizado igual
  ao do jar nas 5 repetições e igual ao da base numa comparação direta.

## Mudança 2 — caminho de cadeia (recusada)

`extend_str` com atalho ASCII (um byte por unidade UTF-16) e `utf16_len` com
`is_ascii()` no lugar de `encode_utf16().count()`. O resultado é o mesmo; o laço deixa de
decodificar duas vezes.

| motor | CPU s (mediana / mínimo) |
|---|---|
| base (mudança 1) | 22.20 / 21.97 |
| novo (1+2) | 22.08 / 21.99 |

- Carga 5.0 a 6.8; piso 0.3%. **A/B 0.995x mediana, 1.001x mínimo: abaixo do piso.** Recusada
  e revertida, como a proposta 2 do CD-TLARS-078. O ganho não paga o risco na parte mais
  sensível da paridade.

## Portas no HEAD desta branch

`cargo test --workspace` verde, clippy `-D warnings` limpo, `cargo fmt --all --check` zero.
As réguas estão no comentário do card.

