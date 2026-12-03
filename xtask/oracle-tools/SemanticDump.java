// Ferramenta de medição do tla-rs (card CD-TLARS-004); não faz parte do produto.
//
// Para cada especificação da lista, roda o front-end do SANY do jar pinado (as mesmas etapas de
// SANY.frontEndMain, menos a validação da tradução PlusCal, que é do card CD-TLARS-010) e grava:
// o texto que o SANY escreve (saída e erro), o veredito e, se a spec foi aceita, o grafo
// semântico no formato canônico abaixo.
//
// O grafo vem do exportador XML do próprio SANY (tla2sany.xml.XMLExporter). O dump não é o XML
// serializado: o DOM é percorrido em ordem fixa e escrito em linhas de texto, com os
// identificadores numéricos (que vêm de contadores globais) renumerados pela ordem em que
// aparecem. A tabela de símbolos do XML é um mapa por hash; o dump nunca usa a ordem dela.
//
// Formato (uma linha por registro; o texto é escapado com \\, \n, \r e \t):
//
//   #stdout TAB <o que o SANY escreveu na saída padrão>
//   #stderr TAB <o que escreveu no erro padrão>      (só se houver)
//   #verdict TAB <accepted | semantic-error | parse-failed | semantic-failed | init-failed | exception <classe> ...>
//   #root TAB <nome do módulo raiz>                  (só se aceita)
//   <profundidade> TAB <elemento> TAB <texto>        (nós do grafo, em pré-ordem)
//   #context TAB <uid canônico>                      (cada entrada da tabela de símbolos)
//   #unreferenced TAB <n>                            (entradas do contexto que ninguém referencia)
//   #end
//
// Uso: java -cp tla2tools.jar SemanticDump.java <pasta de saída> <lista>
// A lista tem uma linha por especificação: <nome do arquivo de saída> TAB <caminho do .tla>.

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import javax.xml.parsers.DocumentBuilderFactory;
import org.w3c.dom.Document;
import org.w3c.dom.Element;
import org.w3c.dom.Node;
import org.w3c.dom.NodeList;
import tla2sany.drivers.InitException;
import tla2sany.drivers.SANY;
import tla2sany.drivers.SemanticException;
import tla2sany.modanalyzer.SpecObj;
import tla2sany.parser.ParseException;
import tla2sany.semantic.ExternalModuleTable;
import tla2sany.semantic.ModuleNode;
import tla2sany.xml.SymbolContext;
import util.ToolIO;

public class SemanticDump {
    public static void main(String[] args) throws Exception {
        if (args.length != 2) {
            System.err.println("uso: SemanticDump <pasta de saída> <lista>");
            System.exit(2);
        }
        Path out = Path.of(args[0]);
        Files.createDirectories(out);
        for (String line : Files.readAllLines(Path.of(args[1]), StandardCharsets.UTF_8)) {
            if (line.isEmpty()) {
                continue;
            }
            String[] parts = line.split("\t", 2);
            Files.writeString(out.resolve(parts[0] + ".sema"), dump(Path.of(parts[1]).toAbsolutePath()),
                StandardCharsets.UTF_8);
        }
    }

    private static String dump(Path file) throws Exception {
        PrintStream realOut = System.out;
        PrintStream realErr = System.err;
        PrintStream realToolOut = ToolIO.out;
        PrintStream realToolErr = ToolIO.err;
        ByteArrayOutputStream stdout = new ByteArrayOutputStream();
        ByteArrayOutputStream stderr = new ByteArrayOutputStream();
        PrintStream capturedOut = new PrintStream(stdout, true, StandardCharsets.UTF_8);
        PrintStream capturedErr = new PrintStream(stderr, true, StandardCharsets.UTF_8);
        String dir = file.getParent().toString();
        String verdict;
        SpecObj spec = null;
        try {
            System.setOut(capturedOut);
            System.setErr(capturedErr);
            ToolIO.out = capturedOut;
            ToolIO.err = capturedErr;
            ToolIO.reset();
            // O jar roda com a pasta da spec como diretório corrente (o runner do oráculo faz isso).
            ToolIO.setUserDir(dir);
            spec = new SpecObj(file.getFileName().toString(), null);
            verdict = frontEnd(spec, capturedOut);
        } catch (Throwable error) {
            verdict = "exception " + error.getClass().getName();
        } finally {
            System.setOut(realOut);
            System.setErr(realErr);
            ToolIO.out = realToolOut;
            ToolIO.err = realToolErr;
        }
        StringBuilder text = new StringBuilder();
        text.append("#stdout\t").append(escape(normalize(stdout.toString(StandardCharsets.UTF_8), dir)))
            .append('\n');
        String errText = stderr.toString(StandardCharsets.UTF_8);
        if (!errText.isEmpty()) {
            text.append("#stderr\t").append(escape(normalize(errText, dir))).append('\n');
        }
        text.append("#verdict\t").append(verdict).append('\n');
        if (verdict.equals("accepted")) {
            try {
                new Canonical(text).write(export(spec));
            } catch (Throwable error) {
                // O exportador XML do SANY lança em alguns grafos aceitos (passo de prova numerado
                // numa lista de definições, por exemplo): o dump registra a classe.
                text.append("#export-exception\t").append(error.getClass().getName()).append('\n');
            }
        }
        return text.append("#end\n").toString();
    }

    /**
     * As etapas de SANY.frontEndMain, sem a validação PlusCal. O veredito diz onde a spec parou:
     * a exceção da etapa (inicialização, parser ou carga de módulos, análise semântica) ou, sem
     * exceção, o nível de erro da spec (0 aceita, 4 erros semânticos).
     */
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

    /** O mesmo percurso de XMLExporter.main: os módulos na ordem da tabela, depois o contexto. */
    private static Document export(SpecObj spec) throws Exception {
        Document doc = DocumentBuilderFactory.newInstance().newDocumentBuilder().newDocument();
        Element root = doc.createElement("modules");
        doc.appendChild(root);
        SymbolContext context = new SymbolContext();
        ExternalModuleTable table = spec.getExternalModuleTable();
        for (ModuleNode module : table.getModuleNodes()) {
            root.appendChild(module.export(doc, context));
        }
        root.insertBefore(context.getContextElement(doc), root.getFirstChild());
        Element name = doc.createElement("RootModule");
        name.appendChild(doc.createTextNode(spec.getName()));
        root.insertBefore(name, root.getFirstChild());
        return doc;
    }

    /**
     * Troca a pasta da spec, o jar e a pasta temporária (onde o SANY extrai os módulos padrão do
     * jar antes de lê-los) pelos marcadores que o normalizador do xtask também usa.
     */
    private static String normalize(String text, String dir) {
        String normalized = text.replace(dir, "<SPECDIR>");
        // Os quadros de pilha trazem números de linha do jar; as mensagens das exceções que a
        // própria JVM gera dependem da versão dela. Nenhum dos dois é comportamento medido.
        normalized = sortExtraParameters(normalized);
        normalized = sortInstantiationLevelErrors(normalized);
        normalized = normalized.replaceAll("(?m)^\\tat .*\\R?", "");
        normalized = normalized.replaceAll("(?m)^\\.\\.\\. \\d+ more\\R?", "");
        normalized = normalized.replaceAll(
            "(java\\.lang\\.(NullPointerException|ArrayIndexOutOfBoundsException|StringIndexOutOfBoundsException"
                + "|NegativeArraySizeException|ClassCastException)|java\\.util\\.EmptyStackException): [^\\n]*",
            "$1");
        String jar = jarPath();
        if (!jar.isEmpty()) {
            normalized = normalized.replace(jar, "<JAR>");
        }
        for (String tmp : temporaryDirectories()) {
            normalized = normalized.replace(tmp, "<TMP>");
        }
        return normalized;
    }

    /**
     * A mensagem "Label X declares extra parameter(s)  a  b  " lista os nomes na ordem de um
     * HashSet por identidade, que muda de execução para execução; os nomes saem em ordem alfabética.
     */
    private static String sortExtraParameters(String text) {
        java.util.regex.Matcher matcher = java.util.regex.Pattern
            .compile("(declares extra parameter\\(s\\)  )((?:[^ \\n]+  )+)").matcher(text);
        StringBuilder out = new StringBuilder();
        while (matcher.find()) {
            List<String> names = new ArrayList<>(List.of(matcher.group(2).trim().split("  ")));
            java.util.Collections.sort(names);
            matcher.appendReplacement(out,
                java.util.regex.Matcher.quoteReplacement(matcher.group(1) + String.join("  ", names) + "  "));
        }
        matcher.appendTail(out);
        return out.toString();
    }

    /**
     * As mensagens "Level error when instantiating module" saem na ordem de iteração de um HashSet
     * de ArgLevelParam, cujo hash vem da identidade dos nós e muda com o programa; cada sequência
     * delas, uma depois da outra, sai em ordem alfabética.
     */
    private static String sortInstantiationLevelErrors(String text) {
        String block = "line \\d+, col \\d+ to line \\d+, col \\d+ of module [^\\n]+\\n\\n"
            + "Level error when instantiating module '[^'\\n]*':\\n[^\\n]*\\n[^\\n]*\\n\\n\\n";
        java.util.regex.Matcher run = java.util.regex.Pattern.compile("(?:" + block + ")+").matcher(text);
        java.util.regex.Pattern one = java.util.regex.Pattern.compile(block);
        StringBuilder out = new StringBuilder();
        while (run.find()) {
            List<String> blocks = new ArrayList<>();
            java.util.regex.Matcher each = one.matcher(run.group());
            while (each.find()) {
                blocks.add(each.group());
            }
            java.util.Collections.sort(blocks);
            run.appendReplacement(out, java.util.regex.Matcher.quoteReplacement(String.join("", blocks)));
        }
        run.appendTail(out);
        return out.toString();
    }

    /** A pasta temporária da JVM, com e sem o prefixo /private do macOS, sem a barra final. */
    private static List<String> temporaryDirectories() {
        List<String> found = new ArrayList<>();
        try {
            String raw = System.getProperty("java.io.tmpdir");
            String canonical = new File(raw).getCanonicalPath();
            for (String candidate : new String[] {canonical, raw}) {
                String trimmed = candidate.endsWith("/") ? candidate.substring(0, candidate.length() - 1) : candidate;
                if (!found.contains(trimmed)) {
                    found.add(trimmed);
                }
                if (trimmed.startsWith("/private/") && !found.contains(trimmed.substring(8))) {
                    found.add(trimmed.substring(8));
                }
            }
        } catch (Exception error) {
            // sem pasta temporária conhecida, nada a trocar
        }
        found.sort((a, b) -> b.length() - a.length());
        return found;
    }

    private static String jarPath() {
        try {
            File jar = new File(SANY.class.getProtectionDomain().getCodeSource().getLocation().toURI());
            return jar.getPath();
        } catch (Exception error) {
            return "";
        }
    }

    static String escape(String text) {
        if (text == null) {
            return "<null>";
        }
        return text.replace("\\", "\\\\").replace("\n", "\\n").replace("\r", "\\r").replace("\t", "\\t");
    }

    /** Escreve o DOM em linhas, renumerando os UIDs pela ordem de aparição. */
    private static final class Canonical {
        private final StringBuilder out;
        private final Map<String, Integer> numbers = new HashMap<>();
        private final List<String> order = new ArrayList<>();
        private final Map<String, Element> context = new HashMap<>();

        Canonical(StringBuilder out) {
            this.out = out;
        }

        void write(Document doc) {
            Element root = doc.getDocumentElement();
            Element contextElement = null;
            List<Element> modules = new ArrayList<>();
            for (Element child : children(root)) {
                switch (child.getTagName()) {
                    case "RootModule":
                        out.append("#root\t").append(escape(child.getTextContent())).append('\n');
                        break;
                    case "context":
                        contextElement = child;
                        break;
                    default:
                        modules.add(child);
                }
            }
            if (contextElement != null) {
                for (Element entry : children(contextElement)) {
                    List<Element> parts = children(entry);
                    context.put(parts.get(0).getTextContent(), parts.get(1));
                }
            }
            for (Element module : modules) {
                node(module, 0);
            }
            // As entradas do contexto, na ordem canônica; imprimir uma pode referenciar outras.
            ArrayDeque<String> pending = new ArrayDeque<>();
            Set<String> done = new HashSet<>();
            int next = 0;
            while (true) {
                while (next < order.size()) {
                    pending.add(order.get(next++));
                }
                String uid = pending.poll();
                if (uid == null) {
                    break;
                }
                Element definition = context.get(uid);
                if (definition != null && done.add(uid)) {
                    out.append("#context\t").append(numbers.get(uid)).append('\n');
                    node(definition, 1);
                }
            }
            out.append("#unreferenced\t").append(context.size() - done.size()).append('\n');
        }

        private void node(Element element, int depth) {
            List<Element> kids = children(element);
            String tag = element.getTagName();
            if (tag.equals("UID")) {
                out.append(depth).append('\t').append("UID").append('\t').append('#')
                    .append(number(element.getTextContent())).append('\n');
                return;
            }
            out.append(depth).append('\t').append(tag);
            if (kids.isEmpty()) {
                out.append('\t').append(escape(element.getTextContent()));
            }
            out.append('\n');
            for (Element kid : kids) {
                node(kid, depth + 1);
            }
        }

        private int number(String uid) {
            Integer known = numbers.get(uid);
            if (known != null) {
                return known;
            }
            numbers.put(uid, numbers.size());
            order.add(uid);
            return numbers.get(uid);
        }

        private static List<Element> children(Element element) {
            List<Element> found = new ArrayList<>();
            NodeList all = element.getChildNodes();
            for (int i = 0; i < all.getLength(); i++) {
                Node child = all.item(i);
                if (child instanceof Element) {
                    found.add((Element) child);
                }
            }
            return found;
        }
    }
}
