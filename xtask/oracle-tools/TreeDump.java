// Ferramenta de medição do tla-rs (card CD-TLARS-003); não faz parte do produto.
//
// Para cada especificação da lista, grava a árvore sintática que o parser do jar pinado
// (TLAplusParser.parse, a mesma chamada de ParseUnit.parseFile) produz, no formato que o parser
// novo também escreve. Uma linha por nó, em pré-ordem (primeiro os filhos de `zero`, depois os de
// `one`; é a ordem de heirs()):
//
//   <profundidade> TAB <kind> TAB <image> TAB <bl>:<bc>:<el>:<ec> TAB <zero> TAB <one> TAB <comentários...>
//
// `kind` é o nome da constante: TLAplusParserConstants para os tokens, SyntaxTreeConstants (N_*)
// para os nós de gramática; nós de token re-tipados levam o kind de N_* e a imagem do token.
// `zero` e `one` são os comprimentos dos dois arrays do nó, ou `-` quando o array é nulo (o
// Generator usa `local()`, que é `zero != null`). Os comentários são os pré-comentários do nó
// (só nós de token os têm), um por coluna. Um filho nulo em heirs() vira uma linha `#null-child`.
//
// Depois da árvore, o final do dump diz como o parse terminou:
//
//   #dependencies TAB <módulo> ... (os módulos de EXTENDS e INSTANCE, em ordem), e então
//   #parsed
//   #failed, seguida de uma linha #error TAB <texto> por ParseError (o texto de reportedError(),
//     com as quebras escritas \n) e de uma linha #stdout TAB <tudo o que o parser imprimiu>
//   #exception TAB <classe> TAB <mensagem>      (exceção que escapou de parse(); é medida do jar;
//     a mensagem é `-` nas exceções que a JVM gera (NullPointerException, ArrayIndexOutOfBounds...):
//     o texto delas muda com a versão da JVM e, depois de muitas repetições, a JVM o omite)
//
// Uma falha ao escrever o dump (da própria ferramenta) aborta a rodada, em vez de virar saída do jar.
// Não percorre EXTENDS nem INSTANCE: é o parser sobre um arquivo só.
//
// Uso: java -cp tla2tools.jar TreeDump.java <pasta de saída> <lista>
// A lista tem uma linha por especificação: <nome do arquivo de saída> TAB <caminho do .tla>.

import java.io.ByteArrayOutputStream;
import java.io.FileInputStream;
import java.io.InputStream;
import java.io.PrintStream;
import java.lang.reflect.Field;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Set;
import tla2sany.configuration.Configuration;
import tla2sany.parser.TLAplusParser;
import tla2sany.parser.TLAplusParserConstants;
import tla2sany.parser.TLAplusParserTokenManager;
import tla2sany.semantic.Context;
import tla2sany.semantic.Errors;
import tla2sany.st.Location;
import tla2sany.st.ParseError;
import tla2sany.st.ParseErrors;
import tla2sany.st.SyntaxTreeConstants;
import tla2sany.st.TreeNode;
import util.ToolIO;

public class TreeDump {
    private static final Set<String> LEX_STATES = new HashSet<>(Arrays.asList(
        "DEFAULT", "PRAGMA", "SPEC", "IN_COMMENT", "EMBEDDED", "IN_EOL_COMMENT"));

    public static void main(String[] args) throws Exception {
        if (args.length != 2) {
            System.err.println("uso: TreeDump <pasta de saída> <lista>");
            System.exit(2);
        }
        Path out = Path.of(args[0]);
        Files.createDirectories(out);
        // A tabela de operadores que o parser consulta é preenchida por Configuration.load, que o
        // SANY chama (drivers/SANY.java) antes de qualquer parse. Sem isso `=` não é operador.
        Context.reInit();
        Configuration.load(new Errors());
        String[] names = kindNames();
        for (String line : Files.readAllLines(Path.of(args[1]), StandardCharsets.UTF_8)) {
            if (line.isEmpty()) {
                continue;
            }
            String[] parts = line.split("\t", 2);
            Files.writeString(out.resolve(parts[0] + ".tree"), dump(Path.of(parts[1]), names),
                StandardCharsets.UTF_8);
        }
    }

    /** O nome de cada kind: tokens em TLAplusParserConstants, nós em SyntaxTreeConstants. */
    private static String[] kindNames() throws Exception {
        int size = SyntaxTreeConstants.NULL_ID + 1;
        for (Field field : SyntaxTreeConstants.class.getDeclaredFields()) {
            if (field.getType() == int.class && field.getName().startsWith("N_")) {
                size = Math.max(size, field.getInt(null) + 1);
            }
        }
        String[] names = new String[size];
        for (Field field : TLAplusParserConstants.class.getDeclaredFields()) {
            if (field.getType() != int.class || LEX_STATES.contains(field.getName())) {
                continue;
            }
            int kind = field.getInt(null);
            if (kind >= 0 && kind < SyntaxTreeConstants.NULL_ID && names[kind] == null) {
                names[kind] = field.getName();
            }
        }
        names[SyntaxTreeConstants.NULL_ID] = "NULL_ID";
        for (Field field : SyntaxTreeConstants.class.getDeclaredFields()) {
            if (field.getType() == int.class && field.getName().startsWith("N_")) {
                names[field.getInt(null)] = field.getName();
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
        PrintStream realOut = ToolIO.out;
        ByteArrayOutputStream captured = new ByteArrayOutputStream();
        TLAplusParser parser;
        boolean parsed;
        try (InputStream in = new FileInputStream(file.toFile())) {
            ToolIO.out = new PrintStream(captured, true, StandardCharsets.UTF_8);
            try {
                parser = new TLAplusParser(in);
                parsed = parser.parse();
            } catch (Throwable error) {
                return "#exception\t" + error.getClass().getName() + "\t"
                    + (jvmGenerated(error) ? "-" : escape(String.valueOf(error.getMessage()))) + "\n";
            } finally {
                ToolIO.out.flush();
                ToolIO.out = realOut;
            }
        }
        StringBuilder out = new StringBuilder();
        if (parsed) {
            write(out, parser.rootNode(), 0, names);
            out.append("#dependencies");
            for (String dependency : parser.dependencies()) {
                out.append('\t').append(escape(dependency));
            }
            return out.append("\n#parsed\n").toString();
        }
        out.append("#failed\n");
        Field field = TLAplusParser.class.getDeclaredField("PErrors");
        field.setAccessible(true);
        for (ParseError error : ((ParseErrors) field.get(parser)).errors()) {
            out.append("#error\t").append(escape(error.reportedError())).append('\n');
        }
        return out.append("#stdout\t").append(escape(captured.toString(StandardCharsets.UTF_8)))
            .append('\n').toString();
    }

    /** Exceções cujo texto a JVM escreve: o dump só guarda a classe. */
    private static boolean jvmGenerated(Throwable error) {
        return error instanceof NullPointerException || error instanceof IndexOutOfBoundsException
            || error instanceof NegativeArraySizeException || error instanceof java.util.EmptyStackException;
    }

    private static void write(StringBuilder out, TreeNode node, int depth, String[] names) {
        Location where = node.getLocation();
        int kind = node.getKind();
        String name = kind >= 0 && kind < names.length && names[kind] != null ? names[kind] : "kind#" + kind;
        out.append(depth).append('\t').append(name).append('\t').append(escape(node.getImage()))
            .append('\t').append(where.beginLine()).append(':').append(where.beginColumn()).append(':')
            .append(where.endLine()).append(':').append(where.endColumn()).append('\t')
            .append(length(node.zero())).append('\t').append(length(node.one()));
        for (String comment : node.getPreComments()) {
            out.append('\t').append(escape(comment));
        }
        out.append('\n');
        for (TreeNode child : node.heirs()) {
            if (child == null) {
                out.append(depth + 1).append("\t#null-child\n");
            } else {
                write(out, child, depth + 1, names);
            }
        }
    }

    private static String length(TreeNode[] array) {
        return array == null ? "-" : Integer.toString(array.length);
    }

    private static String escape(String text) {
        return text.replace("\\", "\\\\").replace("\n", "\\n").replace("\r", "\\r")
            .replace("\t", "\\t");
    }
}
