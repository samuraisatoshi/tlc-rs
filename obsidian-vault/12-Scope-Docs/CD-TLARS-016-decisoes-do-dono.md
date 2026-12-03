# CD-TLARS-016: decisões do dono

## Problema

Três decisões travavam o plano: o nome do binário e do crate de linha de comando, o lugar do repositório do ACVC, e a quem pertence o código novo e sob qual licença ele é distribuído. O dono pediu que o agente assuma a condução do projeto e decida.

## Valor

Com as três decisões registradas, o parser (card CD-TLARS-003) pode abrir a primeira campanha do ACVC sem pendência, o crate de linha de comando tem nome antes de existir, e o `NOTICE` diz o que o projeto afirma sobre a origem e a propriedade do código.

## Fronteiras
Dentro do escopo:

- Escolher e registrar o nome do binário e do crate de linha de comando: `tlc-rs` para o binário (compatível com `tlc2.TLC`) e `tla-cli` para o crate, como já previa a arquitetura.
- Criar o repositório do ACVC em `/Users/jfoc/Documents/DevLabs/rea/tla-rs-acvc`, pasta própria ao lado do repositório git do projeto e fora dele, e abrir a campanha `tla-rs-parser` com três métricas: `arvore_identica` (maximizar: quantos dos `.tla` aceitos sintaticamente têm a árvore igual à do SANY), `erros_sintaxe_iguais` (maximizar: quantos dos 4 erros de sintaxe do corpus têm a mesma mensagem e posição) e `linhas_rust` (minimizar: linhas do parser sem contar testes). Os tokens da sessão entram por `spend`.
- Registrar a propriedade do código novo e a licença dos arquivos derivados, e refletir isso no `NOTICE`: o código novo é atribuído ao dono do projeto ou aos seus clientes, conforme contrato, como diz o aviso das sessões; os arquivos derivados do TLA+ Tools seguem MIT, com o aviso de copyright do original e a citação do arquivo e das linhas de origem.

Fora do escopo:

- Criar o repositório remoto no Azure DevOps e fazer push: continuam exigindo aprovação explícita do dono pelas ferramentas do ASB.
- Qualquer mudança de licença do código derivado: ele segue MIT, com o aviso de copyright do original.
## Dependências

Nenhuma. O critério do ACVC precisa estar cumprido antes da primeira hipótese do [[CD-TLARS-003-parser-ast-modulos-padrao]].
