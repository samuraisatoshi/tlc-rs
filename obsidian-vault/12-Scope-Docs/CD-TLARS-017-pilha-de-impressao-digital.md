# CD-TLARS-017: pilha de impressão digital

## Problema
Quando uma exceção sai de um valor durante a reexecução do estado que falhou, o TLC não imprime a pilha de expressões aninhadas: imprime "TLC was unable to fingerprint", a pilha de valores (a posição da expressão que criou cada valor por onde a exceção passou, da mais interna à mais externa, com índice 0 na mais externa) e o motivo (a mensagem da exceção original). O nome engana: a pilha não vem só do cálculo da impressão digital. Na reexecução o jar usa um avaliador que marca cada valor composto com a expressão que o criou, e qualquer operação sobre um valor marcado (impressão digital, pertinência, tamanho, enumeração, comparação) embrulha a exceção que sai dela. Um valor sem marca não embrulha; se nenhum valor da cadeia tem marca, a exceção segue como era e o resultado é a pilha de expressões aninhadas.

O binário novo não marca valores nem monta essa pilha. Hoje ele reconhece só a falha que veio do cálculo da impressão digital de um estado, imprime o motivo e escreve na própria saída que a pilha não está disponível. Isso erra de dois jeitos: falta a pilha, e a falha de um valor sem marca sai como "unable to fingerprint" quando o jar imprimiria a pilha de expressões aninhadas. Falha de operação que não é impressão digital (o `\subseteq` do `EmptySubsetEq`) o binário trata como pilha aninhada, e o jar a trata como falha de impressão digital.

No corpus, `EmptySubsetEq`, `FingerprintExceptionInit` e `FingerprintExceptionNext` dependem disso (os três únicos pares com essa mensagem entre os 209 que o binário verifica), e a régua de especificações sorteadas ainda tem uns 3% de pares iguais a esses.
## Valor
A saída do erro de impressão digital fica igual à do jar, e o aviso provisório "the fingerprint stack trace is not available" deixa de existir. É o último texto de erro do TLC que o binário ainda não reproduz por inteiro nos pares do corpus que ele verifica.

## Fronteiras
Dentro do escopo:

- A origem (a expressão que criou o valor) registrada só enquanto o avaliador reexecuta o estado que falhou, nos mesmos pontos em que o jar a marca, e esquecida quando a reexecução termina.
- A exceção que sai de uma operação sobre um valor marcado vira falha de impressão digital, com a cadeia de valores marcados por onde passou; valores sem marca não entram; o resultado e o código de saída são os do jar (a reexecução do estado inicial e a do estado seguinte).
- O texto da pilha: índices a partir de 0 na expressão mais externa, a mais interna primeiro, sem repetir a mesma expressão em seguida, e o motivo (mensagem da exceção original, a mais interna da cadeia).
- A saída sem reexecução fica como estava: sem registro ligado nada muda, e o tempo da busca não piora de forma medida.
- A conferência: os três pares do corpus iguais ao jar, casos novos medidos no jar (a falha vem de impressão digital, de pertinência, de valor sem marca, de valor aninhado), e a regressão inteira das outras réguas.

Fora do escopo:

- Outras mensagens de erro (a pilha de expressões aninhadas é do card 007, já feita).
- Liveness (card 009) e PlusCal (card 010).
- Valores sem identidade própria no binário (intervalos e escalares): onde o jar marca um objeto desses, a diferença é declarada e medida, não escondida.
- Mais de um worker, `-continue` e demais opções do card 018.
## Dependências
Depende de [[CD-TLARS-007-cli-e-saida-compativeis]] (a saída inteira e a régua por processo) e de [[CD-TLARS-005-valores-e-avaliador]] (os valores e o avaliador).

## Perguntas difíceis
- O jar marca o objeto Java, e o binário compartilha valores por contagem de referência: onde uma conta do avaliador devolve um valor que já existia, o jar marca esse mesmo objeto (e a marca nova substitui a antiga), e o binário precisa fazer igual para a pilha sair igual.
- Valores sem objeto próprio (intervalos, inteiros, booleanos, cadeias) não carregam marca. O jar marca um intervalo só quando uma conta o devolve nos pontos que marcam (domínio de função, diferença, interseção, união); se algum caso do corpus ou das especificações sorteadas cair aí, a diferença fica medida e declarada.
- A exceção passa por operações de valor que o binário implementa de outro jeito que o jar (uma chama a outra); a regra de não repetir a mesma expressão em seguida cobre o caso comum, e só a medida contra o jar diz se sobra alguma ordem diferente.
- Falha de memória e exceção de Java sem mensagem: o motivo sai vazio no binário; só a medida diz se isso aparece.
- A reexecução do jar não é a execução normal: o avaliador marcado também registra a pilha de expressões, e a exceção embrulhada não congela essa pilha como a exceção de avaliação congela. O que o jar imprime tem de sair igual nos dois caminhos (estado inicial e estado seguinte).

## Feito e medido
Decisão D27 em [[Motivacao-e-Decisoes]]. Branch `feat/CD-TLARS-017` (derivada da `feat/CD-TLARS-023`), sprint `SP-TLARS-015`.

O que foi feito:

- `tla-value/src/source.rs`: o registro de origens (a expressão que criou cada valor), por objeto compartilhado, numa tabela da thread que guarda uma referência ao valor marcado; ligado e desligado pela reexecução (`callstack::start_recording` e `finish_recording`); `Unmarked` para avaliar sem marcar valores novos; `source::guard`, o equivalente do `catch (RuntimeException | OutOfMemoryError e)` de cada operação do jar.
- Os ganchos: 25 operações de `Value` (impressão digital, comparação e igualdade, pertinência, tamanho, `isFinite`, `\subseteq`, enumeração, normalização, cópia profunda, `EXCEPT`, aplicação e seleção, `DOMAIN`, permutação, impressão, conversão para função, e a diferença, a interseção e a união dos reduzíveis) embrulham a exceção quando o valor tem origem. Fora da reexecução a conta é uma leitura de contador atômico.
- `ErrorClass::Fingerprint` e `ValueError::origins`: a falha de impressão digital carrega a cadeia de origens e a causa; a parada pedida por quem recebe os estados e o limite de execução do card 019 passam sem embrulho; ela não é `EvalException` nem `TLCRuntimeException`.
- `tla-eval`: `set_source` nos pontos em que o jar marca (conjunto de tuplas, de registros e de funções, conjunto por enumeração e por compreensão, partes, união, diferença, interseção, união de dois, tupla, registro, função, `DOMAIN` e operador passado como argumento); `refresh` (a cópia que o avaliador que registra faz do conjunto por compreensão, da função preguiçosa e do operador, que perdem a origem); `untracked` (a `VIEW`); `render_fingerprint_stack` (o texto da pilha).
- `tla-check`: a reexecução do estado inicial e a do estado seguinte imprimem a falha de impressão digital antes de qualquer outro tratamento, com o código 2147 e o código de saída 75; a bandeira `fingerprint_failed` e o aviso provisório saíram. O `xtask` deixou de ter a categoria de pares pendentes do card 017.

O que foi medido, tudo contra o jar pinado:

- `cli-check` completo, em release: 209 de 209 pares iguais (eram 206), 0 diferentes, 253 decisões do ASB iguais e nenhum arquivo deixado ao lado da spec; casos dirigidos: 58 iguais (46 + 12 novos), 16 recusas e 2 de ajuda, sem diferença.
- 12 casos dirigidos novos, medidos no jar (`xtask/cli-fixtures`, classe `same`): a chamada de tupla fora do domínio, o registro com a cadeia de conjuntos, a função preguiçosa, o invariante com chamada de tupla, a constante (que sai como pilha aninhada, sem marca), o conjunto por compreensão (também pilha aninhada), o `\subseteq`, o `EXCEPT`, a união com um conjunto enorme (`\cup`), a `VIEW`, duas ações e a restrição.
- Sondagem própria com 60 especificações que o jar e o binário rodaram lado a lado, com o binário final (ações, restrição, restrição de ação, propriedade, visão, `ENABLED`, `UNCHANGED`, `LET`, operador como argumento, registros, tuplas, conjuntos de funções e de registros, produto cartesiano, e erros comuns de avaliação em valores marcados): 59 iguais. A sondagem achou duas diferenças que o card corrigiu (o conjunto por compreensão e a função preguiçosa, que perdem a origem ao sair do avaliador, e a `VIEW`) e uma que não é do card: `x = UNION {SUBSET(SUBSET(1..36))}` derruba o binário com pânico em `tla-check/src/checker/init.rs:84` (código 3), quando o jar sai com a mensagem de estouro e o código 255; é defeito antigo do tratamento do estado inicial que falhou, anotado como pendência.
- Lotes de especificações sorteadas (`xtask/generators/gen_eval_specs.py` e `run_cli_batches.sh`, sementes 21 a 30, 100 por semente, as mesmas em que 32 pares estavam pendentes): **999 pares comparados, 999 iguais ao jar, 0 diferentes** (a semente 25 teve 99 pares na régua: um par ficou sem comparação do lado do jar). Antes do card eram 968 iguais e 32 pendentes. Os lotes não se versionam: o gerador e a semente os regeram, e os dados foram apagados depois da análise. Detalhes em [[Oraculo-Resultados-do-Corpus]], seção "Atualização do card 017".
- `check-check` 274 de 274; `eval-check` 300 de 306 (as mesmas 6: `DepthFirstTerminate`, `UserModuleOverride` e quatro de PlusCal); suíte do workspace com 656 testes passando (eram 635); `clippy -D warnings` limpo.
- Tempo do corpus em release (`cli-check --only corpus`, três rodadas alternadas contra o binário do card anterior, com o lote sorteado rodando ao lado): 48,0, 46,2 e 46,3 s antes; 47,5, 47,5 e 47,0 s depois (46,8 contra 47,3 s em média, 1%, dentro da variação entre rodadas).

Dois achados do jar que mudaram o desenho: a `CallStackTool` troca o conjunto por compreensão, a função preguiçosa e o operador por cópias que não herdam a origem (por isso o `FpSetPredNested` e a constante saem como pilha aninhada), e a `VIEW` de um estado é avaliada pelo avaliador com que o programa começou (por isso a pilha aninhada da `VIEW` mostra só as expressões do estado inicial).

## O que ainda é desconhecido
Diferenças declaradas, não medidas (nenhuma apareceu no corpus, na sondagem própria nem nos lotes sorteados):

- Valores sem objeto próprio no binário (intervalos, inteiros, booleanos, cadeias) não têm origem. O jar marca um intervalo onde uma conta o devolve (domínio de função, diferença, interseção e união dos reduzíveis), e uma exceção que passasse por esse intervalo teria uma linha a mais na pilha do jar.
- O jar troca por cópia, no avaliador que registra, o conjunto por compreensão, a função preguiçosa e o operador passado como argumento; aqui o objeto é o mesmo e perde a marca. Se outra referência ao mesmo objeto (guardada numa constante já calculada) for usada depois, o jar a mantém marcada e o binário não.
- Um valor preguiçoso criado na primeira passagem e avaliado só na reexecução usa, no jar, o avaliador comum da primeira passagem (sem origem e sem registro de pilha); o binário tem um avaliador só e o marca. Só aparece com função ou conjunto por compreensão guardados numa constante calculada antes do erro.
- Um erro de valor marcado que sai de dentro de um método de módulo (`Cardinality` sobre `SUBSET` enorme, por exemplo): lido no código do `MethodValue` do jar, que embrulha qualquer exceção sem mensagem em `TLC_MODULE_VALUE_JAVA_METHOD_OVERRIDE` com o stack trace de Java no lugar da mensagem; o binário escreve a mensagem da causa. Inferido do código, não medido; o texto do jar não se reproduz.
- Falta de memória na reexecução (`OutOfMemoryError`): o jar também embrulha; o binário não tem essa exceção.
- Exceção de Java sem mensagem (um pânico de `NullPointerException`): o motivo sai vazio no binário.
- `UNION {SUBSET(SUBSET(1..36))}` no estado inicial: pânico do binário (código 3) onde o jar sai com a mensagem de estouro e o código 255. Não é desta pilha: é o tratamento do estado inicial cuja impressão falha ao ser mostrada. Virou o card [[CD-TLARS-024-estado-inicial-que-falha-ao-ser-mostrado]].
