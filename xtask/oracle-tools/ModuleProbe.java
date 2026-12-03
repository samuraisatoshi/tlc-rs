// Ferramenta de medição do tla-rs (card CD-TLARS-005); não faz parte do produto.
//
// Lista, para cada classe de módulo do TLC (`tlc2.module.*`), os métodos que `getDeclaredMethods()`
// devolve na ordem do jar pinado, com o que o avaliador decide a partir deles: se são públicos,
// estáticos, finais ou sintéticos, quantos parâmetros têm, a assinatura exata de `Method.toString()`
// (é o texto de `<Java Method: ...>` e das mensagens de erro de `MethodValue`) e se levam a
// anotação `@TLAPlusOperator`. O gerador `gen_modules.py` lê este arquivo e escreve a tabela de
// métodos do avaliador novo, de modo que a ordem e as assinaturas vêm do jar e não de uma cópia
// à mão.
//
// Formato (uma linha por método; o texto é escapado com \\, \n, \r e \t):
//
//   #class TAB <nome da classe> TAB <número de métodos declarados>
//   #method TAB <classe> TAB <nome> TAB <modificadores> TAB <parâmetros> TAB <sintético 0|1> TAB <anotações> TAB <Method.toString()>
//   #registry TAB <nome Java> TAB <nome TLA>      (o que `TLARegistry` guardou depois de carregar tudo)
//   #end
//
// Uso: java -cp tla2tools.jar:<classes> ModuleProbe <saída>

import java.lang.annotation.Annotation;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.TreeMap;
import tlc2.tool.impl.TLARegistry;

public class ModuleProbe {
    private static final String[] CLASSES = {
        "AnySet", "Bags", "FiniteSets", "Integers", "Naturals", "Randomization", "Sequences", "Strings",
        "TLC", "TransitiveClosure",
    };

    public static void main(String[] args) throws Exception {
        StringBuilder out = new StringBuilder();
        for (String name : CLASSES) {
            Class<?> cls = Class.forName("tlc2.module." + name);
            Method[] methods = cls.getDeclaredMethods();
            out.append("#class\t").append(name).append('\t').append(methods.length).append('\n');
            for (Method method : methods) {
                StringBuilder annotations = new StringBuilder();
                for (Annotation annotation : method.getAnnotations()) {
                    if (annotations.length() > 0) {
                        annotations.append(',');
                    }
                    annotations.append(annotation.annotationType().getSimpleName());
                }
                out.append("#method\t").append(name).append('\t').append(method.getName()).append('\t')
                    .append(Modifier.toString(method.getModifiers())).append('\t')
                    .append(method.getParameterCount()).append('\t')
                    .append(method.isSynthetic() ? 1 : 0).append('\t')
                    .append(annotations).append('\t')
                    .append(escape(method.toString())).append('\n');
            }
        }
        // `TLARegistry` não expõe o conteúdo: sonda os nomes Java que as classes registram.
        TreeMap<String, String> registry = new TreeMap<>();
        for (String name : CLASSES) {
            for (Method method : Class.forName("tlc2.module." + name).getDeclaredMethods()) {
                String mapped = TLARegistry.get(method.getName());
                if (mapped != null) {
                    registry.put(method.getName(), mapped);
                }
            }
        }
        registry.forEach((java, tla) -> out.append("#registry\t").append(java).append('\t').append(escape(tla)).append('\n'));
        out.append("#end\n");
        Files.writeString(Path.of(args[0]), out.toString(), StandardCharsets.UTF_8);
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
