// Ferramenta de medição do tla-rs (card CD-TLARS-002); não faz parte do produto.
//
// Para cada especificação da lista, grava a sequência de tokens que o analisador léxico do jar
// pinado (TLAplusParserTokenManager) produz, no formato que o léxico novo também escreve:
//
//   <nome do token> TAB <texto> TAB <linha>:<coluna do início> TAB <linha>:<coluna do fim>
//   #end-module | #end-of-file | #lexical-error TAB <mensagem>
//
// O percurso imita o parser: um módulo de cada vez, com aninhamento por _BM0/END_MODULE, e
// SwitchTo(0) ao fechar o módulo de fora (javacc/tla+.jj, CompilationUnit). Não chama o parser.
//
// Uso: java -cp tla2tools.jar TokenDump.java <pasta de saída> <lista>
// A lista tem uma linha por especificação: <nome do arquivo de saída> TAB <caminho do .tla>.

import java.io.FileInputStream;
import java.io.InputStream;
import java.lang.reflect.Field;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Set;
import tla2sany.parser.TLAplusParser;
import tla2sany.parser.TLAplusParserConstants;
import tla2sany.parser.TLAplusParserTokenManager;
import tla2sany.parser.Token;
import tla2sany.parser.TokenMgrError;

public class TokenDump {
    private static final Set<String> LEX_STATES = new HashSet<>(Arrays.asList(
        "DEFAULT", "PRAGMA", "SPEC", "IN_COMMENT", "EMBEDDED", "IN_EOL_COMMENT"));

    public static void main(String[] args) throws Exception {
        if (args.length != 2) {
            System.err.println("uso: TokenDump <pasta de saída> <lista>");
            System.exit(2);
        }
        Path out = Path.of(args[0]);
        Files.createDirectories(out);
        String[] names = kindNames();
        for (String line : Files.readAllLines(Path.of(args[1]), StandardCharsets.UTF_8)) {
            if (line.isEmpty()) {
                continue;
            }
            String[] parts = line.split("\t", 2);
            Files.writeString(out.resolve(parts[0] + ".tokens"), dump(Path.of(parts[1]), names),
                StandardCharsets.UTF_8);
        }
    }

    /** O nome da constante de cada espécie de token, em TLAplusParserConstants. */
    private static String[] kindNames() throws Exception {
        String[] names = new String[TLAplusParserConstants.tokenImage.length];
        for (Field field : TLAplusParserConstants.class.getDeclaredFields()) {
            if (field.getType() != int.class || LEX_STATES.contains(field.getName())) {
                continue;
            }
            int kind = field.getInt(null);
            if (kind >= 0 && kind < names.length && names[kind] == null) {
                names[kind] = field.getName();
            }
        }
        return names;
    }

    /** bracketCount é estático no gerado; zerá-lo a cada arquivo equivale a uma JVM nova por spec. */
    private static void resetBracketCount() throws Exception {
        Field field = TLAplusParserTokenManager.class.getDeclaredField("bracketCount");
        field.setAccessible(true);
        field.setInt(null, 0);
    }

    private static String dump(Path file, String[] names) throws Exception {
        resetBracketCount();
        StringBuilder out = new StringBuilder();
        String end;
        try (InputStream in = new FileInputStream(file.toFile())) {
            TLAplusParserTokenManager tokens = new TLAplusParser(in).token_source;
            int depth = 0;
            for (;;) {
                Token token;
                try {
                    token = tokens.getNextToken();
                } catch (TokenMgrError error) {
                    end = "lexical-error\t" + escape(error.getMessage());
                    break;
                }
                String name = names[token.kind] != null ? names[token.kind] : "kind#" + token.kind;
                out.append(name).append('\t').append(escape(token.image)).append('\t')
                    .append(token.beginLine).append(':').append(token.beginColumn).append('\t')
                    .append(token.endLine).append(':').append(token.endColumn).append('\n');
                if (token.kind == TLAplusParserConstants.EOF) {
                    end = "end-of-file";
                    break;
                }
                if (token.kind == TLAplusParserConstants._BM0 || token.kind == TLAplusParserConstants._BM1
                    || token.kind == TLAplusParserConstants._BM2) {
                    depth++;
                } else if (token.kind == TLAplusParserConstants.END_MODULE) {
                    depth--;
                    if (depth <= 0) {
                        tokens.SwitchTo(0);
                        end = "end-module";
                        break;
                    }
                }
            }
        }
        return out.append('#').append(end).append('\n').toString();
    }

    private static String escape(String text) {
        return text.replace("\\", "\\\\").replace("\n", "\\n").replace("\r", "\\r")
            .replace("\t", "\\t");
    }
}
