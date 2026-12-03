---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: escopo
---
# CD-TLARS-008: integração no ASB

## Problema
Cancelado em 2026-10-27, por decisão do dono (D26 em [[Motivacao-e-Decisoes]]). O card previa um adaptador do lado do ASB: trocar o `scripts/tlc.sh` e o handler do `formal-spec.tlc-run` para usar o `tlc-rs`. O dono decidiu que não faz sentido alterar nada no ASB: o tla-rs é independente do ASB neste momento. O documento fica como registro do cancelamento e, abaixo, do contrato público do `tlc-rs` para quem integrar um dia, no ASB ou em outro lugar.
## Valor
Nenhum a entregar neste card. O que valia nele, o contrato público do `tlc-rs`, já é do próprio programa e está na ajuda selada (`tlc-rs -h`); a seção "Contrato público do tlc-rs" resume o que um integrador precisa saber.
## Fronteiras
Dentro do escopo: nada.

Fora do escopo, tudo o que o card previa e agora não será feito:

- Qualquer alteração no repositório do ASB (o `scripts/tlc.sh`, o handler do `formal-spec.tlc-run`, os limites por variáveis do wrapper).
- Qualquer código, caminho ou variável do ASB dentro do tla-rs (D21).
- Remover o jar do ASB.

Continua valendo, como régua e não como integração: o `xtask` mede a compatibilidade do `tlc-rs` com a chamada que o ASB faz ao jar (`oracle-run --call asb` e a decisão do ASB no `cli-check`), rodando só o jar e o `tlc-rs` sobre as specs, sem tocar no ASB.
## Dependências
Nenhuma. O 009 (liveness) e o 010 (tradutor PlusCal) dependem do 007, e não do 008; o 008 não bloqueava nem era bloqueado por nenhum card que continue no plano.

## Contrato público do tlc-rs

O que qualquer chamador (o ASB, um outro programa, um agent LLM) pode contar do `tlc-rs`, medido nos cards 007, 019, 020, 021 e 022. A fonte autoritativa é a ajuda selada do próprio programa (`tlc-rs -h` e `tlc-rs <tópico> -h`); este resumo não a substitui.

- Chamada: `tlc-rs [opções] <Spec>[.tla]`, na pasta da especificação, com `-config <arquivo>` (o padrão é `<Spec>.cfg`). Não precisa de Java. As opções do `tlc2.TLC` 2.19 que o programa executa dão a mesma saída que o jar; as que ele ainda não reproduz são recusadas por escrito (código 2), nunca ignoradas.
- Veredito: só vale como "válido" o código de saída 0 junto com a linha `Model checking completed. No error has been found.` na saída padrão. Violações e erros seguem a tabela de códigos do TLC (10 a 14, 75 a 77, 150, 151, 255). O programa recusa por escrito os modelos com propriedade temporal e os módulos com algoritmo PlusCal, em vez de dar um veredito só de segurança.
- Códigos próprios: 1 é erro de uso, 2 é recusa (nada foi verificado), 3 é defeito ou ajuda que não bate com o selo, e 4 é parada por um limite (a verificação não terminou e não é veredito).
- Saída: tudo o que o TLC escreve vai à saída padrão; as recusas (2) e os defeitos (3) vão ao erro padrão.
- Recursos opcionais, desligados por padrão e fora do espaço de nomes do TLC: limites (`--tlcrs-max-time`, `--tlcrs-max-output`, `--tlcrs-max-memory`, `--tlcrs-max-disk`, também em percentual do espaço livre) e o histórico de execuções por hash do trabalho (`--tlcrs-history`, `--tlcrs-home` e o comando `--tlcrs-runs list|show|clean`), com as variáveis `TLCRS_*`.
- Ajuda para agents: `-h`, `-help`, `--help` e `<tópico> -h`, em ASCII puro, com código 0 e uma linha de selo com o SHA-256 do texto. O selo protege a edição simples do texto no binário; quem integrar e quiser detectar uma troca conjunta fixa, do lado dele, o SHA-256 do executável e o do manifesto `golden/help-seals.tsv`.
- Compatibilidade medida contra o jar pinado: 209 de 209 pares do corpus iguais (eram 206 de 209 até o card 017, que fez a pilha de impressão digital), e a decisão que o ASB toma com a chamada dele igual em 253 pares, sem deixar arquivo ao lado da spec; 50 modelos que o jar aprovou são recusados pelo `tlc-rs` (liveness e PlusCal ainda não portados).
