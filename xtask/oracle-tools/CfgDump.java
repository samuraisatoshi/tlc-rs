// Ferramenta de medição do tla-rs (card CD-TLARS-002); não faz parte do produto.
//
// Para cada arquivo `.cfg` da lista, roda o leitor de configuração do TLC do jar pinado
// (tlc2.tool.impl.ModelConfig.parse) e grava o que ele leu, ou o erro que ele lançou:
//
//   <campo> TAB <valor> ...          uma linha por campo e por elemento, na ordem abaixo
//   #parsed                          o arquivo foi aceito
//   #exception TAB <classe> TAB <mensagem>   o arquivo foi recusado
//
// Valores: id:<texto>, int:<n>, bool:<true|false>, string:<texto>, model:<nome> e
// set:{<valor>,<valor>} (os elementos na ordem em que foram lidos). Tabela de hash do Java não
// tem ordem: módulos e nomes saem ordenados.
//
// Uso: java -cp tla2tools.jar CfgDump.java <pasta de saída> <lista>
// A lista tem uma linha por arquivo: <nome do arquivo de saída> TAB <caminho do .cfg>.

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Hashtable;
import java.util.List;
import tlc2.tool.ConfigFileException;
import tlc2.tool.impl.ModelConfig;
import tlc2.util.Vect;
import tlc2.value.impl.BoolValue;
import tlc2.value.impl.IntValue;
import tlc2.value.impl.ModelValue;
import tlc2.value.impl.SetEnumValue;
import tlc2.value.impl.StringValue;

public class CfgDump {
    public static void main(String[] args) throws Exception {
        if (args.length != 2) {
            System.err.println("uso: CfgDump <pasta de saída> <lista>");
            System.exit(2);
        }
        Path out = Path.of(args[0]);
        Files.createDirectories(out);
        for (String line : Files.readAllLines(Path.of(args[1]), StandardCharsets.UTF_8)) {
            if (line.isEmpty()) {
                continue;
            }
            String[] parts = line.split("\t", 2);
            Files.writeString(out.resolve(parts[0] + ".cfgdump"), dump(parts[1]), StandardCharsets.UTF_8);
        }
    }

    private static String dump(String path) {
        StringBuilder out = new StringBuilder();
        try {
            ModelConfig config = new ModelConfig(path, null);
            config.parse();
            describe(config, out);
            out.append("#parsed\n");
        } catch (Throwable error) {
            // A mensagem de um NullPointerException depende de nomes de variáveis locais do
            // compilador e não faz parte do contrato; só as outras entram no dump.
            boolean stable = error instanceof ConfigFileException || error instanceof NumberFormatException;
            out.setLength(0);
            out.append("#exception\t").append(error.getClass().getName()).append('\t')
                .append(stable ? escape(String.valueOf(error.getMessage())) : "").append('\n');
        }
        return out.toString();
    }

    @SuppressWarnings("rawtypes")
    private static void describe(ModelConfig config, StringBuilder out) {
        constants("constant", "", config.getConstants(), out);
        Hashtable modConstants = config.getModConstants();
        for (Object module : sorted(modConstants)) {
            constants("mod-constant", escape((String) module) + "\t", (Vect) modConstants.get(module), out);
        }
        Hashtable overrides = config.getOverrides();
        for (Object name : sorted(overrides)) {
            out.append("override\t").append(escape((String) name)).append('\t')
                .append(escape((String) overrides.get(name))).append('\n');
        }
        Hashtable modOverrides = config.getModOverrides();
        for (Object module : sorted(modOverrides)) {
            Hashtable defs = (Hashtable) modOverrides.get(module);
            for (Object name : sorted(defs)) {
                out.append("mod-override\t").append(escape((String) module)).append('\t')
                    .append(escape((String) name)).append('\t')
                    .append(escape((String) defs.get(name))).append('\n');
            }
        }
        names("constraint", config.getConstraints(), out);
        names("action-constraint", config.getActionConstraints(), out);
        names("invariant", config.getInvariants(), out);
        names("property", config.getProperties(), out);
        single("init", config.getInit(), out);
        single("next", config.getNext(), out);
        single("view", config.getView(), out);
        single("symmetry", config.getSymmetry(), out);
        single("spec", config.getSpec(), out);
        single("type", config.getType(), out);
        single("type-constraint", config.getTypeConstraint(), out);
        single("check-deadlock", String.valueOf(config.getCheckDeadlock()), out);
    }

    /** Cada elemento é [nome, argumentos..., valor]. */
    @SuppressWarnings("rawtypes")
    private static void constants(String field, String prefix, Vect lines, StringBuilder out) {
        for (int i = 0; i < lines.size(); i++) {
            Vect line = (Vect) lines.elementAt(i);
            out.append(field).append('\t').append(prefix).append(escape((String) line.elementAt(0)));
            for (int j = 1; j < line.size(); j++) {
                out.append('\t').append(show(line.elementAt(j)));
            }
            out.append('\n');
        }
    }

    @SuppressWarnings("rawtypes")
    private static void names(String field, Vect values, StringBuilder out) {
        for (int i = 0; i < values.size(); i++) {
            out.append(field).append('\t').append(escape((String) values.elementAt(i))).append('\n');
        }
    }

    private static void single(String field, String value, StringBuilder out) {
        out.append(field).append('\t').append(escape(String.valueOf(value))).append('\n');
    }

    @SuppressWarnings({"rawtypes", "unchecked"})
    private static List<Object> sorted(Hashtable table) {
        List<Object> keys = new ArrayList<Object>(table.keySet());
        Collections.sort(keys, (a, b) -> ((String) a).compareTo((String) b));
        return keys;
    }

    private static String show(Object value) {
        if (value instanceof String) {
            return "id:" + escape((String) value);
        } else if (value instanceof IntValue) {
            return "int:" + ((IntValue) value).val;
        } else if (value instanceof BoolValue) {
            return "bool:" + ((BoolValue) value).val;
        } else if (value instanceof StringValue) {
            return "string:" + escape(((StringValue) value).val.toString());
        } else if (value instanceof ModelValue) {
            return "model:" + escape(((ModelValue) value).val.toString());
        } else if (value instanceof SetEnumValue) {
            SetEnumValue set = (SetEnumValue) value;
            StringBuilder out = new StringBuilder("set:{");
            for (int i = 0; i < set.elems.size(); i++) {
                if (i > 0) {
                    out.append(',');
                }
                out.append(show(set.elems.elementAt(i)));
            }
            return out.append('}').toString();
        }
        return "?" + value.getClass().getName();
    }

    private static String escape(String text) {
        return text.replace("\\", "\\\\").replace("\n", "\\n").replace("\r", "\\r")
            .replace("\t", "\\t");
    }
}
