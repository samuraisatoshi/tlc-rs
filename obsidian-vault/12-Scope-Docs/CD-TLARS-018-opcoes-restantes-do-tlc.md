# CD-TLARS-018: opções restantes do TLC

## Problema
O objetivo do tla-rs é a mesma entrada e a mesma saída do `tlc2.TLC`. O card 007 entregou o programa `tlc-rs` com as opções que mudam a saída de um jeito que o binário já reproduz (`-config`, `-fp`, `-seed`, `-deadlock`, `-workers`, `-metadir`, `-nowarning`, `-maxSetSize`, `-gzip`, `-fpbits`, `-fpmem` e `-modelcheck`). Todas as outras opções que o jar aceita são recusadas por escrito, com código de saída 2, porque cada uma tem um efeito visível que o binário ainda não produz. Esta lista é o que falta para a entrada ficar idêntica.

## Valor
Cada opção que sai da lista de recusadas é uma chamada do jar que passa a dar o mesmo resultado no binário, sem o chamador precisar mudar.

## Fronteiras
Dentro do escopo, uma tarefa por grupo, cada uma com a régua do jar (casos de linha de comando e pares do corpus que a exercitam):

- Saída: `-terse` (valores não expandidos no `Print`), `-difftrace` (só as diferenças entre estados no traço), `-view` (a `VIEW` ao imprimir estados), `-tool` (a saída com códigos de mensagem para o Toolbox) e `-userFile` (o `Print` também num arquivo).
- Busca: `-continue` (seguir depois de uma violação de invariante) e `-dfid` (busca em profundidade iterativa).
- Simulação: `-simulate`, `-depth` e `-aril`, que dependem do gerador aleatório da simulação.
- Cobertura: `-coverage`.
- Disco e retomada: `-checkpoint`, `-recover`, `-cleanup` e `-dump`, que dependem de gravar e ler a pasta de estados.
- Liveness: `-lncheck`, junto com o card 009.
- Geração de módulo de erro: `-generateSpecTE` e `-debug`.

Fora do escopo: o paralelismo real (vários workers de verdade, não só o número mostrado na linha de início), que fica sem card.

## Dependências
Depende de [[CD-TLARS-007-cli-e-saida-compativeis]]. A parte de `-lncheck` anda com [[CD-TLARS-009-liveness-e-fairness]].
