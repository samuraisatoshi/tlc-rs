---
atualizado: "2026-10-17"
projeto: tla-rs
tipo: ferramenta
---
# MCP REA

Neste projeto o REA serve para provar a identidade e o conteúdo do jar, não para ler seu comportamento: ele não decompila Java, e a fonte oficial cobre essa necessidade.

## O que é

- O servidor MCP `rea`, pacote `rea-agents` na versão 6.4.0, registrado no escopo do usuário em `~/.claude.json` com o comando `npx -y rea-agents@6.4.0 mcp`.
- Faz engenharia reversa de binários nativos, pacotes e artefatos, devolvendo evidência com identificadores. A regra de ouro é separar o que foi observado, inferido e desconhecido, citando o ID da evidência.

## O que ele entrega com um JAR aberto

- `open_binary` abre o jar como arquivo `zip` do tipo `archive` e confere o SHA-256.
- `inspect_artifact` devolve o inventário completo, endereçado por conteúdo: nós, ocorrências e arestas. No jar pinado foram 1.067 nós, com `logical_path`, `declared_size` e `compressed_size` por entrada.
- `extract_artifact` materializa o conteúdo numa pasta escolhida. Não foi usado nesta análise.
- Resultados muito grandes são gravados em arquivo e devem ser consultados com `jq` (o inventário do jar tinha 1,2 milhão de caracteres).

## O que ele NÃO faz com um JAR

- Não decompila bytecode da JVM. Ghidra, Hopper e IDA recusam alvos do tipo archive, e as ferramentas `inspect_managed_*` são para assemblies .NET.
- Para ler bytecode sem instalar nada, use o `javap` do JDK (`javap -p -c -classpath <jar> <classe>`). Ele mostra assinaturas e instruções, não código-fonte.

## Como usar neste projeto

1. Inventariar um jar candidato e comparar com o pinado (hash, manifesto, pacotes). Foi o que se fez para escolher o alvo.
2. Reconfirmar a identidade do jar antes de cada rodada importante de paridade.
3. Quando o comportamento do original for ambíguo e a fonte não bastar, recorrer ao oráculo (rodar o jar) e, só como último recurso, ao `javap` da classe específica.
4. Fechar a sessão com `close_binary` ao terminar.

## Outros alvos

O REA também analisa binários Mach-O, APK e firmware com Hopper, Ghidra ou IDA como provedores de decompilação. Isso não é necessário ao tla-rs, mas as lições de uso estão em [[Licoes-Operacionais]]: o timeout fixo de 120 s do Hopper, os servidores `rea mcp` órfãos que seguram leases e o Ghidra sem binários nativos para macOS.

Veja [[Uso-Conjunto-REA-ASB-ACVC]] para a divisão de papéis entre as três ferramentas.
