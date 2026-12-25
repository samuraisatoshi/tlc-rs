// Ferramenta de medição do tla-rs (card CD-TLARS-005, tarefa de valores); não faz parte do produto.
//
// Roda um SCRIPT de valores nas classes de valor do jar pinado (tlc2.value.impl.*) e grava o que
// cada operação devolve ou o erro que lança. Uma JVM por script: a tabela de nomes internados e a
// tabela de valores de modelo são globais no jar, e os nomes entram nela na ordem do script (a
// ferramenta não interna nenhum nome por conta própria; o fim do dump traz a tabela inteira).
//
// Script (um comando por linha, argumentos separados por TAB; linhas vazias e linhas que começam
// por # são ignoradas; \\, \n, \r e \t escapam texto; $N refere o N-ésimo valor definido):
//
//   Construtores (definem $N, sem imprimir): bool true|false, int N, str TEXTO, mv NOME, undef,
//     set $a ..., setn $a ... (normalizado), interval LO HI, tuple $a ..., rec NOME $v ...,
//     recn NOME $v ... (normalizado), fcn $d $v ..., fcnn $d $v ... (normalizado),
//     fcni LO $v ... (domínio LO..LO+n-1); os conjuntos preguiçosos: cup $a $b, cap $a $b,
//     diff $a $b, unionv $a (new UnionValue), union $a (UnionValue.union, que junta conjuntos
//     enumerados de conjuntos enumerados), subset $a, sofcns $d $r, sofrcds NOME $v ... e
//     sofrcdsn NOME $v ... (normalizado), softuples $a ... (os dois últimos e `union` podem falhar
//     e então ocupam o número com nulo).
//   Operações que imprimem: print, ppr, pprtext TEXTO [LARGURA], cmp $a $b, eq $a $b, mem $e $s,
//     size, finite, norm, deepnorm, isnorm, defined, elems, elemsn (a enumeração em ordem NORMALIZED),
//     empty, subseteq $a $b (isSubsetEq, TRUE ou FALSE), kind, fp $a (a impressão digital de 64 bits,
//     16 dígitos hexadecimais, com o polinômio do -fp 0), hash $a (hashCode), fpstate $a ... (a impressão
//     digital de um estado: os valores na ordem, cada um estendendo a anterior), fpx TIPO ARG [SEMENTE]
//     (uma extensão de FP64 sozinha: TIPO é byte, char, int, long ou str; SEMENTE em hexadecimal).
//   Operações que definem um valor novo (mesmo nulo ou com erro) e o imprimem: except $t K $p1..$pK $v, excepts $t N (K $p..
//     $v)..., apply $f $x, applyargs $f $x ..., select $f $x (ou null), selectpath $v $p ..., domain $f,
//     tosetenum, totuple, torcd, tofcn, rcup $a $b, rcap $a $b, rdiff $a $b (os de Reducible: conjunto
//     enumerado e intervalo) (ou null).
//
// Saída (uma linha por operação, depois das linhas "out" que ela escreveu em ToolIO.out):
//
//   out TAB <linha escrita na saída>
//   ok TAB <k> TAB <resultado>            (k é o número da linha do comando, contando só comandos)
//   err TAB <k> TAB <classe> TAB <código> TAB <mensagem>
//   #intern TAB <n>, depois <número> TAB <nome> por linha, e #end
//
// Uso: java -cp tla2tools.jar:<classes> ValueDump <script> <saída>

import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import tlc2.pprint.PrettyPrint;
import tlc2.tool.EvalControl;
import tlc2.tool.EvalException;
import tlc2.util.FP64;
import tlc2.value.Values;
import tlc2.value.impl.FunctionValue;
import tlc2.value.impl.BoolValue;
import tlc2.value.impl.Enumerable;
import tlc2.value.impl.Reducible;
import tlc2.value.impl.SetCapValue;
import tlc2.value.impl.SetCupValue;
import tlc2.value.impl.SetDiffValue;
import tlc2.value.impl.SetOfFcnsValue;
import tlc2.value.impl.SetOfRcdsValue;
import tlc2.value.impl.SetOfTuplesValue;
import tlc2.value.impl.SubsetValue;
import tlc2.value.impl.UnionValue;
import tlc2.value.impl.FcnRcdValue;
import tlc2.value.impl.IntValue;
import tlc2.value.impl.IntervalValue;
import tlc2.value.impl.ModelValue;
import tlc2.value.impl.RecordValue;
import tlc2.value.impl.SetEnumValue;
import tlc2.value.impl.StringValue;
import tlc2.value.impl.TupleValue;
import tlc2.value.impl.UndefValue;
import tlc2.value.impl.Value;
import tlc2.value.impl.ValueEnumeration;
import tlc2.value.impl.ValueExcept;
import util.Assert;
import util.ToolIO;
import util.UniqueString;

public class ValueDump {
    private static final List<Value> VALUES = new ArrayList<>();
    private static final java.util.Set<String> DEFINING = java.util.Set.of("except", "excepts", "apply",
        "applyargs", "select", "selectpath", "domain", "tosetenum", "totuple", "torcd", "tofcn", "union",
        "sofrcds", "sofrcdsn", "rcup", "rcap", "rdiff", "permute");
    /** O máximo de elementos que `elems` percorre antes de parar. */
    private static final int ELEMS_LIMIT = 20000;
    private static final StringBuilder OUT = new StringBuilder();
    private static final ByteArrayOutputStream CAPTURE = new ByteArrayOutputStream();

    public static void main(String[] args) throws Exception {
        if (args.length != 2) {
            System.err.println("uso: ValueDump <script> <saída>");
            System.exit(2);
        }
        List<String> lines = Files.readAllLines(Path.of(args[0]), StandardCharsets.UTF_8);
        FP64.Init(0);
        PrintStream captured = new PrintStream(CAPTURE, true, StandardCharsets.UTF_8);
        ToolIO.out = captured;
        ToolIO.err = captured;
        // Uma pilha grande: a ferramenta pode descer fundo em valores aninhados.
        Thread worker = new Thread(null, () -> run(lines), "values", 256L << 20);
        worker.start();
        worker.join();
        OUT.append("#intern\t");
        StringBuilder table = new StringBuilder();
        int count = 0;
        int misses = 0;
        for (int tok = 0; misses < 1000; tok++) {
            UniqueString name = UniqueString.uidToUniqueString(tok);
            if (name == null) {
                misses++;
                continue;
            }
            misses = 0;
            table.append(tok).append('\t').append(escape(name.toString())).append('\n');
            count++;
        }
        OUT.append(count).append('\n').append(table).append("#end\n");
        Files.writeString(Path.of(args[1]), OUT.toString(), StandardCharsets.UTF_8);
    }

    private static void run(List<String> lines) {
        int command = 0;
        for (String line : lines) {
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            String[] t = line.split("\t", -1);
            int before = VALUES.size();
            try {
                String result = execute(t);
                flushOutput();
                if (result != null) {
                    OUT.append("ok\t").append(command).append('\t').append(escape(result)).append('\n');
                }
            } catch (Throwable error) {
                flushOutput();
                OUT.append("err\t").append(command).append('\t').append(describe(error)).append('\n');
            }
            // uma operação que define um valor ocupa o seu número mesmo quando falha
            if (DEFINING.contains(t[0]) && VALUES.size() == before) {
                VALUES.add(null);
            }
            command++;
        }
    }

    private static void flushOutput() {
        String text = CAPTURE.toString(StandardCharsets.UTF_8);
        CAPTURE.reset();
        if (text.isEmpty()) {
            return;
        }
        for (String line : text.split("\n", -1)) {
            if (!line.isEmpty()) {
                OUT.append("out\t").append(escape(line)).append('\n');
            }
        }
    }

    private static Value v(String token) {
        if (!token.startsWith("$")) {
            throw new IllegalArgumentException("referência inválida: " + token);
        }
        return VALUES.get(Integer.parseInt(token.substring(1)));
    }

    private static Value[] values(String[] t, int from) {
        Value[] out = new Value[t.length - from];
        for (int i = from; i < t.length; i++) {
            out[i - from] = v(t[i]);
        }
        return out;
    }

    /**
     * Define um valor novo e devolve o texto do resultado dele. Um resultado nulo também ocupa um
     * número ($N seguinte), para que os scripts numerem os valores sempre do mesmo jeito; usá-lo
     * depois é NullPointerException.
     */
    private static String define(Value value) {
        VALUES.add(value);
        if (value == null) {
            return "null";
        }
        return "$" + (VALUES.size() - 1) + "=" + value.toString();
    }

    private static String execute(String[] t) {
        switch (t[0]) {
            // construtores
            case "bool" -> VALUES.add(t[1].equals("true") ? BoolValue.ValTrue : BoolValue.ValFalse);
            case "int" -> VALUES.add(IntValue.gen(Integer.parseInt(t[1])));
            case "str" -> VALUES.add(new StringValue(unescape(t[1])));
            case "mv" -> VALUES.add(ModelValue.make(unescape(t[1])));
            case "undef" -> VALUES.add(UndefValue.ValUndef);
            case "set" -> VALUES.add(new SetEnumValue(values(t, 1), false));
            case "setn" -> VALUES.add(new SetEnumValue(values(t, 1), true));
            case "interval" -> VALUES.add(new IntervalValue(Integer.parseInt(t[1]), Integer.parseInt(t[2])));
            case "tuple" -> VALUES.add(new TupleValue(values(t, 1)));
            case "rec", "recn" -> {
                int n = (t.length - 1) / 2;
                UniqueString[] names = new UniqueString[n];
                Value[] vals = new Value[n];
                for (int i = 0; i < n; i++) {
                    names[i] = UniqueString.uniqueStringOf(unescape(t[1 + 2 * i]));
                    vals[i] = v(t[2 + 2 * i]);
                }
                VALUES.add(new RecordValue(names, vals, t[0].equals("recn")));
            }
            case "fcn", "fcnn" -> {
                int n = (t.length - 1) / 2;
                Value[] dom = new Value[n];
                Value[] vals = new Value[n];
                for (int i = 0; i < n; i++) {
                    dom[i] = v(t[1 + 2 * i]);
                    vals[i] = v(t[2 + 2 * i]);
                }
                VALUES.add(new FcnRcdValue(dom, vals, t[0].equals("fcnn")));
            }
            case "fcni" -> {
                int low = Integer.parseInt(t[1]);
                Value[] vals = values(t, 2);
                VALUES.add(new FcnRcdValue(new IntervalValue(low, low + vals.length - 1), vals));
            }
            case "cup" -> VALUES.add(new SetCupValue(v(t[1]), v(t[2])));
            case "cap" -> VALUES.add(new SetCapValue(v(t[1]), v(t[2])));
            case "diff" -> VALUES.add(new SetDiffValue(v(t[1]), v(t[2])));
            case "unionv" -> VALUES.add(new UnionValue(v(t[1])));
            case "union" -> VALUES.add(UnionValue.union(v(t[1])));
            case "subset" -> VALUES.add(new SubsetValue(v(t[1])));
            case "sofcns" -> VALUES.add(new SetOfFcnsValue(v(t[1]), v(t[2])));
            case "sofrcds", "sofrcdsn" -> {
                int n = (t.length - 1) / 2;
                UniqueString[] names = new UniqueString[n];
                Value[] vals = new Value[n];
                for (int i = 0; i < n; i++) {
                    names[i] = UniqueString.uniqueStringOf(unescape(t[1 + 2 * i]));
                    vals[i] = v(t[2 + 2 * i]);
                }
                VALUES.add(new SetOfRcdsValue(names, vals, t[0].equals("sofrcdsn")));
            }
            case "softuples" -> VALUES.add(new SetOfTuplesValue(values(t, 1)));
            // operações que imprimem
            case "print" -> {
                return v(t[1]).toString();
            }
            case "ppr" -> {
                return Values.ppr(v(t[1]).toString());
            }
            case "pprtext" -> {
                return PrettyPrint.mypp(unescape(t[1]), t.length > 2 ? Integer.parseInt(t[2]) : 80);
            }
            case "cmp" -> {
                return String.valueOf(v(t[1]).compareTo(v(t[2])));
            }
            case "eq" -> {
                return String.valueOf(v(t[1]).equals(v(t[2])));
            }
            case "mem" -> {
                return String.valueOf(v(t[2]).member(v(t[1])));
            }
            case "size" -> {
                return String.valueOf(v(t[1]).size());
            }
            case "finite" -> {
                return String.valueOf(v(t[1]).isFinite());
            }
            case "norm" -> {
                v(t[1]).normalize();
                return String.valueOf(v(t[1]).isNormalized());
            }
            case "deepnorm" -> {
                v(t[1]).deepNormalize();
                return String.valueOf(v(t[1]).isNormalized());
            }
            case "isnorm" -> {
                return String.valueOf(v(t[1]).isNormalized());
            }
            case "defined" -> {
                return String.valueOf(v(t[1]).isDefined());
            }
            case "kind" -> {
                return String.valueOf((int) v(t[1]).getKind());
            }
            case "fp" -> {
                return hex(v(t[1]).fingerPrint(FP64.New()));
            }
            case "hash" -> {
                return String.valueOf(v(t[1]).hashCode());
            }
            case "fpstate" -> {
                long fp = FP64.New();
                for (Value value : values(t, 1)) {
                    fp = value.fingerPrint(fp);
                }
                return hex(fp);
            }
            case "fpx" -> {
                long seed = t.length > 3 ? Long.parseUnsignedLong(t[3], 16) : FP64.New();
                return hex(switch (t[1]) {
                    case "byte" -> FP64.Extend(seed, (byte) Integer.parseInt(t[2]));
                    case "char" -> FP64.Extend(seed, (char) Integer.parseInt(t[2]));
                    case "int" -> FP64.Extend(seed, Integer.parseInt(t[2]));
                    case "long" -> FP64.Extend(seed, Long.parseLong(t[2]));
                    case "str" -> FP64.Extend(seed, unescape(t[2]));
                    default -> throw new IllegalArgumentException("tipo de extensão desconhecido: " + t[1]);
                });
            }
            case "empty" -> {
                return String.valueOf(v(t[1]).isEmpty());
            }
            case "subseteq" -> {
                return ((Enumerable) v(t[1])).isSubsetEq(v(t[2])).toString();
            }
            case "elems", "elemsn" -> {
                Enumerable source = (Enumerable) v(t[1]);
                ValueEnumeration e = t[0].equals("elemsn") ? source.elements(Enumerable.Ordering.NORMALIZED) : source.elements();
                StringBuilder sb = new StringBuilder("[");
                Value x;
                boolean first = true;
                int shown = 0;
                while ((x = e.nextElement()) != null) {
                    if (shown++ == ELEMS_LIMIT) {
                        // um conjunto que não acaba (um produto de zero conjuntos) não trava a medição
                        sb.append(", <limite>");
                        break;
                    }
                    sb.append(first ? "" : ", ").append(x.toString());
                    first = false;
                }
                return sb.append("]").toString();
            }
            // operações que definem um valor novo
            case "permute" -> {
                // permute $v n $a1 $b1 ...: a permutação de valores de modelo a1->b1, ... aplicada a v
                ModelValue.setValues();
                int n = Integer.parseInt(t[2]);
                java.lang.reflect.Constructor<tlc2.value.impl.MVPerm> constructor;
                tlc2.value.impl.MVPerm perm;
                try {
                    constructor = tlc2.value.impl.MVPerm.class.getDeclaredConstructor();
                    constructor.setAccessible(true);
                    perm = constructor.newInstance();
                } catch (ReflectiveOperationException e) {
                    throw new IllegalStateException(e);
                }
                for (int i = 0; i < n; i++) {
                    perm.put((ModelValue) v(t[3 + 2 * i]), (ModelValue) v(t[4 + 2 * i]));
                }
                return define((Value) v(t[1]).permute(perm));
            }
            case "except" -> {
                int k = Integer.parseInt(t[2]);
                Value[] path = new Value[k];
                for (int i = 0; i < k; i++) {
                    path[i] = v(t[3 + i]);
                }
                return define(v(t[1]).takeExcept(new ValueExcept(path, v(t[3 + k]))));
            }
            case "excepts" -> {
                int n = Integer.parseInt(t[2]);
                ValueExcept[] exs = new ValueExcept[n];
                int at = 3;
                for (int j = 0; j < n; j++) {
                    int k = Integer.parseInt(t[at++]);
                    Value[] path = new Value[k];
                    for (int i = 0; i < k; i++) {
                        path[i] = v(t[at++]);
                    }
                    exs[j] = new ValueExcept(path, v(t[at++]));
                }
                return define(v(t[1]).takeExcept(exs));
            }
            case "apply" -> {
                return define(((FunctionValue) v(t[1])).apply(v(t[2]), EvalControl.Clear));
            }
            case "applyargs" -> {
                return define(((FunctionValue) v(t[1])).apply(values(t, 2), EvalControl.Clear));
            }
            case "select" -> {
                return define(((FunctionValue) v(t[1])).select(v(t[2])));
            }
            case "selectpath" -> {
                return define(v(t[1]).select(values(t, 2)));
            }
            case "domain" -> {
                return define(((FunctionValue) v(t[1])).getDomain());
            }
            case "rcup" -> {
                return define(((Reducible) v(t[1])).cup(v(t[2])));
            }
            case "rcap" -> {
                return define(((Reducible) v(t[1])).cap(v(t[2])));
            }
            case "rdiff" -> {
                return define(((Reducible) v(t[1])).diff(v(t[2])));
            }
            case "tosetenum" -> {
                return define(v(t[1]).toSetEnum());
            }
            case "totuple" -> {
                return define(v(t[1]).toTuple());
            }
            case "torcd" -> {
                return define(v(t[1]).toRcd());
            }
            case "tofcn" -> {
                return define(v(t[1]).toFcnRcd());
            }
            default -> throw new IllegalArgumentException("comando desconhecido: " + t[0]);
        }
        return null;
    }

    private static String hex(long fp) {
        return String.format("%016x", fp);
    }

    /** classe, código de erro do TLC (ou -) e mensagem (só a classe, se a JVM é que gerou). */
    private static String describe(Throwable error) {
        String code = "-";
        if (error instanceof EvalException) {
            code = Integer.toString(((EvalException) error).getErrorCode());
        } else if (error instanceof Assert.TLCRuntimeException) {
            code = Integer.toString(((Assert.TLCRuntimeException) error).errorCode);
        }
        String name = error.getClass().getName();
        boolean generated = name.startsWith("java.");
        String message = generated || error.getMessage() == null ? "" : error.getMessage();
        return name + "\t" + code + "\t" + escape(message);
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

    private static String unescape(String text) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            if (c == '\\' && i + 1 < text.length()) {
                char n = text.charAt(++i);
                switch (n) {
                    case 'n' -> out.append('\n');
                    case 'r' -> out.append('\r');
                    case 't' -> out.append('\t');
                    case '\\' -> out.append('\\');
                    default -> out.append('\\').append(n);
                }
            } else {
                out.append(c);
            }
        }
        return out.toString();
    }
}
