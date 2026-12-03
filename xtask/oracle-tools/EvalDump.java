// Ferramenta de medição do tla-rs (card CD-TLARS-005); não faz parte do produto.
//
// Roda o avaliador do TLC do jar pinado sobre UMA especificação e o seu .cfg, sem o verificador de
// modelos inteiro, e grava o que o avaliador produz num dump de texto. A sequência de checagens é a
// de ModelChecker/Worker (processa o cfg e a spec, confere os ASSUME, gera os estados iniciais,
// confere restrições e invariantes, expande os sucessores na ordem em que o avaliador os gera), com
// uma busca em largura LIMITADA a um número de estados. A busca daqui é régua, não produto: a busca
// de verdade é o card CD-TLARS-006. Diferenças deliberadas em relação ao verificador: uma invariante
// falsa e um deadlock não param a exploração (só um erro de avaliação, um estado ilegal ou o limite
// de estados), porque o que se mede é o que o avaliador calcula, e não onde o verificador desiste.
//
// Formato (uma linha por registro; o texto é escapado com \\, \n, \r e \t):
//
//   #limits TAB max-states=<n>
//   #spec TAB <nome do .tla> TAB <nome do .cfg>
//   #construct-error TAB <classe> TAB <código> TAB <mensagem>   (a spec ou o cfg foram recusados)
//   #actions TAB <n>                                            (as ações em que o Next se divide)
//   #action TAB <i> TAB <nome ou -> TAB <localização>
//   #invariants TAB <n> ; #invariant TAB <i> TAB <nome>
//   #impliedinits TAB <n> ; #impliedinit-name TAB <i> TAB <nome>
//   #impliedactions TAB <n> ; #impliedaction-name TAB <i> TAB <nome>
//   #assume TAB <código de retorno de checkAssumptions>
//   #init TAB <fp> TAB <good|illegal> TAB <in-model 0|1> TAB <new|dup>
//   #state TAB <k> TAB <fp> TAB <texto do estado como o TLC o imprime>
//   #inv TAB <k> TAB <i> TAB <true|false|error classe código mensagem>
//   #expand TAB <k>
//   #succ TAB <k> TAB <ação> TAB <fp> TAB <good|illegal> TAB <in-model 0|1> TAB <new|dup>
//   #impliedinit TAB <k> TAB <i> TAB <true|false|error ...>     (propriedades de estado inicial)
//   #implied TAB <k> TAB <i> TAB <true|false|error ...>         (ações implicadas, por sucessor)
//   #succs TAB <k> TAB <quantos sucessores o avaliador gerou>
//   #out TAB <linha escrita na saída> ; #err TAB <linha escrita no erro>
//   #error TAB <fase> TAB <classe> TAB <código> TAB <mensagem>  (para a exploração)
//   #no-actions TAB <na fila>                                   (Next sem ações: a exploração acaba)
//   #truncated TAB <expandidos> TAB <na fila>                   (parou no limite de estados)
//   #truncated TAB init TAB <estados>                           (idem, ainda nos estados iniciais)
//   #timeout TAB <segundos>                                     (só o oráculo: a JVM passou do prazo)
//   #complete TAB <estados> TAB <expandidos>                    (esgotou a fila)
//   #intern TAB <quantos nomes> ; TAB <número> TAB <nome> por linha   (a tabela de nomes ao fim)
//   #end
//
// O que o SANY escreve ao carregar a spec ("Parsing file", "Semantic processing of module") e a
// linha "Starting..." (com a hora) não entram: o primeiro já é medido pela análise semântica e
// os dois carregam a pasta temporária ou a hora. O resto do que a spec imprime entra como #out.
//
// Uso: java -cp tla2tools.jar:<classes> EvalDump <.tla absoluto> <.cfg absoluto> <saída> <estados>
// O diretório de trabalho é o sandbox da spec (o oráculo do TLC faz o mesmo).

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.OutputStream;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayDeque;
import java.util.HashSet;
import java.util.Set;
import tlc2.tool.Action;
import tlc2.tool.EvalException;
import tlc2.tool.INextStateFunctor;
import tlc2.tool.IStateFunctor;
import tlc2.tool.TLCState;
import tlc2.tool.impl.FastTool;
import tlc2.util.FP64;
import tlc2.value.RandomEnumerableValues;
import util.Assert;
import util.SimpleFilenameToStream;
import util.ToolIO;
import util.UniqueString;

public class EvalDump {
    private static final StringBuilder DUMP = new StringBuilder();
    private static String specDir;

    /** Para a exploração no primeiro erro, como o verificador de modelos. */
    private static class Stop extends RuntimeException {
        Stop() {
            super(null, null, false, false);
        }
    }

    public static void main(String[] args) throws Exception {
        if (args.length != 4) {
            System.err.println("uso: EvalDump <.tla> <.cfg> <saída> <estados>");
            System.exit(2);
        }
        Path tla = Path.of(args[0]).toAbsolutePath();
        Path cfg = Path.of(args[1]).toAbsolutePath();
        int maxStates = Integer.parseInt(args[3]);
        specDir = tla.getParent().toString();
        // Uma pilha grande: a pilha padrão estoura em specs recursivas fundas e a régua só quer saber
        // o que o avaliador calcula.
        Thread worker = new Thread(null, () -> run(tla, cfg, maxStates), "eval", 512L << 20);
        worker.start();
        worker.join();
        appendInternTable();
        DUMP.append("#end\n");
        Files.writeString(Path.of(args[2]), DUMP.toString(), StandardCharsets.UTF_8);
    }

    /**
     * A tabela de nomes internados (`UniqueString`) ao fim da execução, na ordem do número de cada
     * nome: o número é a ordem da primeira internação, e o jar compara cadeias, valores de modelo e
     * nomes de campo de registro por ele. Qualquer diferença de ordem na construção do avaliador
     * aparece aqui, mesmo quando nenhum estado difere.
     */
    private static void appendInternTable() {
        java.util.List<Integer> toks = new java.util.ArrayList<>();
        java.util.List<String> names = new java.util.ArrayList<>();
        // Os números começam em 1; o zero e os buracos não têm nome. A varredura para no primeiro
        // buraco longo depois do último nome.
        int misses = 0;
        for (int tok = 0; misses < 1000; tok++) {
            UniqueString name = UniqueString.uidToUniqueString(tok);
            if (name == null) {
                misses++;
                continue;
            }
            misses = 0;
            toks.add(tok);
            names.add(normalize(name.toString()));
        }
        canonicalizeMethodNames(names);
        StringBuilder rows = new StringBuilder();
        for (int i = 0; i < toks.size(); i++) {
            rows.append(toks.get(i)).append('\t').append(escape(names.get(i))).append('\n');
        }
        DUMP.append("#intern\t").append(toks.size()).append('\n').append(rows);
    }

    /**
     * Os nomes de métodos de `tlc2.module.Sequences` que nenhum módulo .tla declara (`Cons`,
     * `SelectInSeq` e `Insert`) entram na tabela na ordem de `getDeclaredMethods()`, que a JVM
     * ordena pelo endereço dos símbolos e que muda de uma execução para outra (cerca de 5% das
     * execuções trocam a ordem). Nenhum valor usa esses nomes; para o dump ser reprodutível, o
     * bloco deles sai sempre na ordem de declaração.
     */
    private static void canonicalizeMethodNames(java.util.List<String> names) {
        java.util.List<String> canonical = java.util.List.of("Cons", "SelectInSeq", "Insert");
        int i = 0;
        while (i < names.size()) {
            if (!canonical.contains(names.get(i))) {
                i++;
                continue;
            }
            int end = i;
            while (end < names.size() && canonical.contains(names.get(end))) {
                end++;
            }
            java.util.List<String> block = new java.util.ArrayList<>(names.subList(i, end));
            block.sort(java.util.Comparator.comparingInt(canonical::indexOf));
            for (int k = 0; k < block.size(); k++) {
                names.set(i + k, block.get(k));
            }
            i = end;
        }
    }

    private static void run(Path tla, Path cfg, int maxStates) {
        PrintStream realOut = System.out;
        PrintStream realErr = System.err;
        PrintStream out = new PrintStream(new LineSink("#out"), true, StandardCharsets.UTF_8);
        PrintStream err = new PrintStream(new LineSink("#err"), true, StandardCharsets.UTF_8);
        try {
            System.setOut(out);
            System.setErr(err);
            ToolIO.out = out;
            ToolIO.err = err;
            DUMP.append("#limits\tmax-states=").append(maxStates).append('\n');
            DUMP.append("#spec\t").append(escape(tla.getFileName().toString())).append('\t')
                .append(escape(cfg.getFileName().toString())).append('\n');
            explore(tla, cfg, maxStates);
        } catch (Stop stop) {
            // o registro do erro já foi escrito
        } catch (Throwable error) {
            error("run", error);
        } finally {
            out.flush();
            err.flush();
            System.setOut(realOut);
            System.setErr(realErr);
        }
    }

    private static void explore(Path tla, Path cfg, int maxStates) {
        String mainFile = tla.getFileName().toString().replaceAll("\\.tla$", "");
        String configFile = cfg.toString().replaceAll("\\.cfg$", "");
        FP64.Init(0);
        RandomEnumerableValues.setSeed(1);
        FastTool tool;
        try {
            tool = new FastTool(mainFile, configFile, new SimpleFilenameToStream());
        } catch (Throwable error) {
            DUMP.append("#construct-error\t").append(describe(error)).append('\n');
            return;
        }
        Action[] actions = tool.getActions();
        DUMP.append("#actions\t").append(actions.length).append('\n');
        for (int i = 0; i < actions.length; i++) {
            Object name = actions[i].getName();
            DUMP.append("#action\t").append(i).append('\t').append(name == null ? "-" : escape(name.toString()))
                .append('\t').append(escape(actions[i].getLocation())).append('\n');
        }
        Action[] invariants = tool.getInvariants();
        String[] invariantNames = tool.getInvNames();
        DUMP.append("#invariants\t").append(invariants.length).append('\n');
        for (int i = 0; i < invariants.length; i++) {
            DUMP.append("#invariant\t").append(i).append('\t').append(escape(invariantNames[i])).append('\n');
        }
        String[] impliedInitNames = tool.getImpliedInitNames();
        DUMP.append("#impliedinits\t").append(impliedInitNames.length).append('\n');
        for (int i = 0; i < impliedInitNames.length; i++) {
            DUMP.append("#impliedinit-name\t").append(i).append('\t').append(escape(impliedInitNames[i])).append('\n');
        }
        String[] impliedActionNames = tool.getImpliedActNames();
        DUMP.append("#impliedactions\t").append(impliedActionNames.length).append('\n');
        for (int i = 0; i < impliedActionNames.length; i++) {
            DUMP.append("#impliedaction-name\t").append(i).append('\t').append(escape(impliedActionNames[i])).append('\n');
        }
        int code = tool.checkAssumptions();
        DUMP.append("#assume\t").append(code).append('\n');
        if (code != 0) {
            return;
        }
        Walk walk = new Walk(tool, invariants, maxStates);
        try {
            tool.getInitStates((IStateFunctor) walk);
        } catch (Stop stop) {
            return;
        } catch (Throwable error) {
            error("init", error);
            return;
        }
        walk.search();
    }

    /** O que o verificador faz com cada estado: fila, conjunto de impressões digitais, checagens. */
    private static class Walk implements INextStateFunctor {
        private final FastTool tool;
        private final Action[] invariants;
        private final Action[] impliedInits;
        private final Action[] implied;
        private final Action[] actions;
        private final int maxStates;
        private final Set<Long> seen = new HashSet<>();
        private final ArrayDeque<TLCState> queue = new ArrayDeque<>();
        private final ArrayDeque<Integer> queueIds = new ArrayDeque<>();
        private int discovered;
        private int expanded;
        private int succs;
        private int currentId = -1;

        Walk(FastTool tool, Action[] invariants, int maxStates) {
            this.tool = tool;
            this.invariants = invariants;
            this.impliedInits = tool.getImpliedInits();
            this.implied = tool.getImpliedActions();
            this.actions = tool.getActions();
            this.maxStates = maxStates;
        }

        /** Estado inicial (IStateFunctor), como em ModelChecker.DoInitFunctor. */
        @Override
        public Object addElement(TLCState state) {
            if (discovered >= maxStates) {
                DUMP.append("#truncated\tinit\t").append(discovered).append('\n');
                throw new Stop();
            }
            if (!tool.isGoodState(state)) {
                DUMP.append("#init\t-\tillegal\t0\t-\n");
                throw new Stop();
            }
            boolean inModel = tool.isInModel(state);
            boolean fresh = true;
            String fp = "-";
            if (inModel) {
                long value = state.fingerPrint();
                fp = hex(value);
                fresh = seen.add(value);
            }
            DUMP.append("#init\t").append(fp).append("\tgood\t").append(inModel ? 1 : 0).append('\t')
                .append(fresh ? "new" : "dup").append('\n');
            if (fresh) {
                int id = record(state, fp);
                if (inModel) {
                    queue.add(state);
                    queueIds.add(id);
                }
                checkInvariants(id, state);
                for (int i = 0; i < impliedInits.length; i++) {
                    final int index = i;
                    report("#impliedinit\t" + id + "\t" + i, () -> tool.isValid(impliedInits[index], state));
                }
            }
            return this;
        }

        /** Sucessor (INextStateFunctor), como em Worker.addElement. */
        @Override
        public Object addElement(TLCState cur, Action action, TLCState succ) {
            succs++;
            if (!tool.isGoodState(succ)) {
                DUMP.append("#succ\t").append(currentId).append('\t').append(indexOf(action))
                    .append("\t-\tillegal\t0\t-\n");
                throw new Stop();
            }
            boolean inModel = tool.isInModel(succ) && tool.isInActions(cur, succ);
            boolean fresh = true;
            String fp = "-";
            if (inModel) {
                long value = succ.fingerPrint();
                fp = hex(value);
                fresh = seen.add(value);
            }
            DUMP.append("#succ\t").append(currentId).append('\t').append(indexOf(action)).append('\t')
                .append(fp).append("\tgood\t").append(inModel ? 1 : 0).append('\t')
                .append(fresh ? "new" : "dup").append('\n');
            int id = -1;
            if (fresh) {
                id = record(succ, fp);
                checkInvariants(id, succ);
            }
            for (int i = 0; i < implied.length; i++) {
                final int index = i;
                report("#implied\t" + currentId + "\t" + i, () -> tool.isValid(implied[index], cur, succ));
            }
            if (inModel && fresh) {
                queue.add(succ);
                queueIds.add(id);
            }
            return this;
        }

        void search() {
            try {
                // Sem ações o verificador termina aqui: com a fila vazia é sucesso, com estados na
                // fila é o erro "No next state actions defined" (ModelChecker.doInit).
                if (actions.length == 0) {
                    DUMP.append("#no-actions\t").append(queue.size()).append('\n');
                    return;
                }
                while (!queue.isEmpty()) {
                    if (discovered >= maxStates) {
                        DUMP.append("#truncated\t").append(expanded).append('\t').append(queue.size())
                            .append('\n');
                        return;
                    }
                    TLCState cur = queue.poll();
                    currentId = queueIds.poll();
                    DUMP.append("#expand\t").append(currentId).append('\n');
                    succs = 0;
                    tool.getNextStates(this, cur);
                    expanded++;
                    DUMP.append("#succs\t").append(currentId).append('\t').append(succs).append('\n');
                }
                DUMP.append("#complete\t").append(discovered).append('\t').append(expanded).append('\n');
            } catch (Stop stop) {
                // já registrado
            } catch (Throwable error) {
                error("next", error);
            }
        }

        private int record(TLCState state, String fp) {
            int id = discovered++;
            DUMP.append("#state\t").append(id).append('\t').append(fp).append('\t')
                .append(escape(state.toString())).append('\n');
            return id;
        }

        private void checkInvariants(int id, TLCState state) {
            for (int i = 0; i < invariants.length; i++) {
                final int index = i;
                report("#inv\t" + id + "\t" + i, () -> tool.isValid(invariants[index], state));
            }
        }

        private int indexOf(Action action) {
            for (int i = 0; i < actions.length; i++) {
                if (actions[i] == action) {
                    return i;
                }
            }
            return -1;
        }
    }

    private interface Check {
        boolean run();
    }

    /** Escreve o resultado de uma checagem; um erro de avaliação para a exploração, como no TLC. */
    private static void report(String prefix, Check check) {
        String result;
        try {
            result = check.run() ? "true" : "false";
        } catch (Throwable error) {
            DUMP.append(prefix).append("\terror\t").append(describe(error)).append('\n');
            throw new Stop();
        }
        DUMP.append(prefix).append('\t').append(result).append('\n');
    }

    private static void error(String phase, Throwable error) {
        DUMP.append("#error\t").append(phase).append('\t').append(describe(error)).append('\n');
    }

    /** classe, código de erro do TLC (ou -) e mensagem. */
    private static String describe(Throwable error) {
        String code = "-";
        if (error instanceof EvalException) {
            code = Integer.toString(((EvalException) error).getErrorCode());
        } else if (error instanceof Assert.TLCRuntimeException) {
            code = Integer.toString(((Assert.TLCRuntimeException) error).errorCode);
        }
        String message = error.getMessage() == null ? "" : error.getMessage();
        return error.getClass().getName() + "\t" + code + "\t" + escape(normalize(message));
    }

    private static String normalize(String text) {
        // O jar extrai os módulos padrão para a pasta temporária da JVM; cada JVM tem a sua.
        String normalized = text;
        String tmp = System.getProperty("java.io.tmpdir");
        if (tmp != null && !tmp.isEmpty()) {
            normalized = normalized.replace(tmp.endsWith("/") ? tmp.substring(0, tmp.length() - 1) : tmp, "<TMP>");
        }
        normalized = normalized.replace(specDir, "<SPECDIR>");
        try {
            String jar = new File(FastTool.class.getProtectionDomain().getCodeSource().getLocation().toURI())
                .getPath();
            normalized = normalized.replace(jar, "<JAR>");
        } catch (Exception ignored) {
            // sem localização do jar não há o que mascarar
        }
        return normalized;
    }

    private static String hex(long value) {
        return String.format("%016x", value);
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

    /** Escreve cada linha completa no dump, na ordem em que o avaliador a imprimiu. */
    private static class LineSink extends OutputStream {
        private final String tag;
        private final ByteArrayOutputStream line = new ByteArrayOutputStream();

        LineSink(String tag) {
            this.tag = tag;
        }

        @Override
        public void write(int b) {
            if (b == '\n') {
                emit();
            } else {
                line.write(b);
            }
        }

        @Override
        public void flush() {
            if (line.size() > 0) {
                emit();
            }
        }

        private void emit() {
            String text = line.toString(StandardCharsets.UTF_8);
            line.reset();
            // O que o SANY e o início do Tool escrevem ao carregar a spec já é medido pela análise
            // semântica (e carrega a pasta temporária e a hora): fica de fora da régua da avaliação.
            if (text.startsWith("Parsing file ") || text.startsWith("Semantic processing of module ")
                || text.startsWith("Starting... (")) {
                return;
            }
            DUMP.append(tag).append('\t').append(escape(normalize(text))).append('\n');
        }
    }
}
