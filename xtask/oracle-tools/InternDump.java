// Ferramenta de medição do tla-rs (card CD-TLARS-005, tarefa de internação); não faz parte do
// produto.
//
// Roda o front-end do SANY do jar pinado (as mesmas etapas de SemanticDump, uma JVM por spec) e
// grava a tabela de nomes internados (`UniqueString`) na ordem do número de cada nome. O número é a
// ordem da primeira internação, e o jar compara cadeias, valores de modelo e nomes de campo por ele
// e o estende no fingerprint de uma cadeia (decisão D20); por isso a sequência é comportamento.
//
// Formato (uma linha por registro; o texto é escapado com \\, \n, \r e \t):
//
//   #verdict TAB <accepted | semantic-error | parse-failed | semantic-failed | init-failed | ...>
//   #intern TAB <quantos nomes>
//   <número> TAB <nome>          (em ordem de número; só os números que existem)
//   #end
//
// Uso: java -cp tla2tools.jar:<classes> InternDump <.tla absoluto> <saída>
// O diretório de trabalho é o sandbox da spec e uma JVM roda uma spec só: a tabela é global.

import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import tla2sany.drivers.InitException;
import tla2sany.drivers.SANY;
import tla2sany.drivers.SemanticException;
import tla2sany.modanalyzer.SpecObj;
import tla2sany.parser.ParseException;
import util.ToolIO;
import util.UniqueString;

public class InternDump {
    public static void main(String[] args) throws Exception {
        if (args.length != 2) {
            System.err.println("uso: InternDump <.tla> <saída>");
            System.exit(2);
        }
        Path tla = Path.of(args[0]).toAbsolutePath();
        String[] result = new String[1];
        // A mesma pilha grande das outras réguas: a pilha padrão estoura em specs fundas.
        Thread worker = new Thread(null, () -> result[0] = dump(tla), "intern", 512L << 20);
        worker.start();
        worker.join();
        Files.writeString(Path.of(args[1]), result[0], StandardCharsets.UTF_8);
    }

    private static String dump(Path file) {
        PrintStream realOut = System.out;
        PrintStream realErr = System.err;
        ByteArrayOutputStream sink = new ByteArrayOutputStream();
        PrintStream captured = new PrintStream(sink, true, StandardCharsets.UTF_8);
        String verdict;
        try {
            System.setOut(captured);
            System.setErr(captured);
            ToolIO.out = captured;
            ToolIO.err = captured;
            ToolIO.reset();
            ToolIO.setUserDir(file.getParent().toString());
            SpecObj spec = new SpecObj(file.getFileName().toString(), null);
            verdict = frontEnd(spec, captured);
        } catch (Throwable error) {
            verdict = "exception " + error.getClass().getName();
        } finally {
            System.setOut(realOut);
            System.setErr(realErr);
        }
        String specDir = file.getParent().toString();
        StringBuilder text = new StringBuilder();
        text.append("#verdict\t").append(verdict).append('\n');
        StringBuilder rows = new StringBuilder();
        int count = 0;
        // Os números começam em 1; o zero e os buracos não têm nome. Nenhuma spec chega perto de
        // 200 mil nomes, e a varredura para no primeiro buraco depois do último nome.
        int misses = 0;
        for (int tok = 0; misses < 1000; tok++) {
            UniqueString name = UniqueString.uidToUniqueString(tok);
            if (name == null) {
                misses++;
                continue;
            }
            misses = 0;
            rows.append(tok).append('\t').append(escape(normalize(name.toString(), specDir))).append('\n');
            count++;
        }
        text.append("#intern\t").append(count).append('\n').append(rows).append("#end\n");
        return text.toString();
    }

    /** As etapas de SANY.frontEndMain, sem a validação PlusCal (as de SemanticDump). */
    private static String frontEnd(SpecObj spec, PrintStream out) throws Exception {
        try {
            SANY.frontEndInitialize(spec, out);
            SANY.frontEndParse(spec, out, false);
            SANY.frontEndSemanticAnalysis(spec, out, true);
        } catch (InitException stop) {
            return "init-failed";
        } catch (ParseException stop) {
            return "parse-failed";
        } catch (SemanticException stop) {
            return "semantic-failed";
        }
        switch (spec.getErrorLevel()) {
            case 0: return "accepted";
            case 3: return "global-context-error";
            case 4: return "semantic-error";
            default: return "error-level-" + spec.getErrorLevel();
        }
    }

    /** Pasta da spec, pasta temporária e jar viram marcadores, como nas outras réguas. */
    private static String normalize(String text, String specDir) {
        String normalized = text;
        String tmp = System.getProperty("java.io.tmpdir");
        if (tmp != null && !tmp.isEmpty()) {
            normalized = normalized.replace(tmp.endsWith("/") ? tmp.substring(0, tmp.length() - 1) : tmp, "<TMP>");
        }
        return normalized.replace(specDir, "<SPECDIR>");
    }

    private static String escape(String text) {
        StringBuilder out = new StringBuilder();
        for (char c : text.toCharArray()) {
            switch (c) {
                case '\\' -> out.append("\\\\");
                case '\n' -> out.append("\\n");
                case '\r' -> out.append("\\r");
                case '\t' -> out.append("\\t");
                default -> out.append(c);
            }
        }
        return out.toString();
    }
}
