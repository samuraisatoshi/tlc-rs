# CD-TLARS-023: tirar a integração com o ASB do plano

## Problema

O plano do tla-rs ainda tem o card `CD-TLARS-008` (integração no ASB) como o próximo da cadeia. Ele exigiria alterar o repositório do ASB (o `scripts/tlc.sh` e o handler do `formal-spec.tlc-run`), e o dono decidiu, em 2026-10-27, que isso não faz sentido: o tla-rs é independente do ASB neste momento. Enquanto o card, o escopo e as menções a ele continuarem no quadro, no vault e na memória, o plano aponta para um trabalho que não será feito e convida a mexer onde não se deve.

## Valor

O plano passa a dizer a verdade: nada é alterado no repositório do ASB, e o `tlc-rs` é um programa que qualquer chamador usa pela linha de comando, pela saída e pelo código de saída. Quem quiser integrá-lo um dia, no ASB ou em outro lugar, encontra o contrato público escrito num só lugar.

## Fronteiras

Dentro do escopo:

- Cancelar o card `CD-TLARS-008` no quadro, com o motivo, sem apagá-lo.
- Reescrever o documento do 008 como registro do cancelamento e do contrato público do `tlc-rs` para quem integrar um dia (códigos de saída, regra do veredito, limites, histórico, âncora de hashes), sem nenhum escopo de alterar o ASB.
- Registrar a decisão D26 (o tla-rs é independente do ASB e nada do ASB é alterado) e acertar o que apontava para o 008: o dashboard, os documentos dos cards 019, 020, 021 e 022 e a memória do projeto.

Fora do escopo:

- Qualquer mudança no repositório do ASB ou no código do tla-rs.
- Remover do `xtask` a medida da chamada do ASB (`oracle-run --call asb`, a decisão do ASB no `cli-check`): ela só roda o jar e o `tlc-rs` sobre as specs e mede a compatibilidade, sem tocar no ASB, e continua sendo régua.
- O card `CD-TLARS-014` (segundo corpus de specs reais): fica como está; se for feito, as specs do ASB entram por cópia, sem alterar nada lá.

## Dependências

- `CD-TLARS-021`, `CD-TLARS-022` e `CD-TLARS-020` já em `done` (esta branch parte da do 020).
- Nenhum card depende do 008: o 009 (liveness) e o 010 (PlusCal) dependem do 007.

## Perguntas difíceis e respostas

Respostas do agente, por delegação do dono, às decisões que o escopo fixa.

- Cancelar ou adiar? Cancelar: o dono disse que não faz sentido alterar o ASB e que o tla-rs é independente "neste momento". O card fica no quadro como cancelado, com o motivo, e só volta se o dono o pedir; não fica no backlog como se fosse o próximo.
- O que acontece com o que o 008 pretendia? O contrato público (códigos 2, 3 e 4, a frase de sucesso como única regra de veredito, os limites, o histórico e o selo da ajuda com o manifesto) já é do `tlc-rs` e está na ajuda selada; o documento do 008 passa a registrar isso para quem integrar. A âncora de fora do selo (o SHA-256 do executável e do manifesto fixados por quem chama) é recomendação a qualquer integrador, e não tarefa do tla-rs.
- E a D21? Continua valendo e fica mais forte: o tla-rs nunca dependeu do ASB e agora nem planeja um adaptador. A parte da D21 que falava de um adaptador opcional do lado do ASB deixa de ser um plano.
- A medida da chamada do ASB na régua é integração? Não: é a mesma régua que mede a compatibilidade com o jar, usando como roteiro a chamada que o ASB faz. Não altera o ASB nem depende dele para rodar.
- Especificação formal em TLA+? Não: é uma mudança de plano e de documentos, sem protocolo. Decisão registrada.
