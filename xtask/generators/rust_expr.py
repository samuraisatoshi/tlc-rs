"""Expressões e tipos do emissor Rust do gerador do parser do tla-rs (card CD-TLARS-003).

Traduz as árvores de `java_parse` (corpo de produções, `jj_3_N` e `jj_3R_N` de
TLAplusParser.java) para métodos de `impl Parser` com `&self` (o estado mutável fica em `Cell` e
`RefCell`, para a ordem de avaliação de Java valer sem empréstimos aninhados). Toda expressão tem
tipo (`int`, `bool`, `String`, `Tok`, `N`, `Arr`, `Op`...) para que `==`, `+`, `.image` e `new
SyntaxTreeNode(...)` virem a chamada certa do runtime escrito à mão (`parser/*.rs`).
"""
import re

from java_parse import JavaError

RUST_KEYWORDS = {
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while",
    "async", "await", "dyn", "abstract", "become", "box", "do", "final", "macro", "override",
    "priv", "typeof", "unsized", "virtual", "yield", "try",
}

RUST_TYPE = {
    "int": "i32", "bool": "bool", "String": "String", "Tok": "Tok", "N": "N", "Arr": "Arr",
    "Op": "Op", "Obj": "Option<String>", "Sel": "Option<Sel>", "MN": "Option<String>",
}
DEFAULT = {
    "int": "0", "bool": "false", "String": "String::new()", "Tok": "NULL_TOK", "N": "N::NULL",
    "Arr": "Arr::null()", "Op": "None", "Obj": "None", "Sel": "None",
}
JAVA_TYPE = {
    "int": "int", "boolean": "bool", "String": "String", "UniqueString": "String", "Token": "Tok",
    "SyntaxTreeNode": "N", "TreeNode": "N", "SyntaxTreeNode[]": "Arr", "TreeNode[]": "Arr",
    "Operator": "Op", "Object": "Obj", "OSelement": "Sel",
}

SET_MIN = 7  # `case` com mais rótulos que isto vira guarda `SET_n.contains`


def snake(name):
    name = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", name)
    name = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", name)
    name = name.lower()
    return name + "_" if name in RUST_KEYWORDS else name


# Métodos do próprio parser que as ações chamam: nome Java -> (tipo de retorno, falível).
THIS_METHODS = {
    "getToken": ("Tok", True), "jj_consume_token": ("Tok", True), "jj_scan_token": ("bool", True),
    "bpa": ("void", True), "epa": ("void", False), "addHeir": ("void", False),
    "getLastHeirs": ("Arr", False), "belchDEF": ("void", True), "isOp": ("bool", False),
    "isInfixOp": ("bool", False), "isPostfixOp": ("bool", False), "isPrefixOp": ("bool", False),
    "ClosedStart": ("bool", False), "isFieldNameToken": ("bool", False), "isGenOp": ("bool", False),
    "isLabel": ("bool", False), "labelDoesNotChangeParse": ("bool", False),
    "checkIndentation": ("void", True), "boxDisc": ("bool", True), "caseSep": ("bool", True),
    "matchFcnConst": ("bool", True), "reduceString": ("String", False),
    "addDependency": ("void", False), "correctedStepNum": ("String", False),
    "pushProofLevel": ("void", True), "popProofLevel": ("void", True),
    "setProofLevel": ("void", True), "getProofLevel": ("int", False),
    "beginsProof": ("bool", False), "correctLevel": ("bool", False),
}

# Campos do parser: nome Java -> (tipo, estilo). `cell`: `self.x.get()`/`.set(v)`; `fn`: `self.x()`/
# `self.set_x(v)`; `const`: só leitura por expressão.
FIELDS = {
    "mn": ("MN", "fn"), "expecting": ("String", "fn"), "lastOp": ("Op", "fn"),
    "anchor": ("N", "cell"), "FairnessHook": ("N", "cell"), "decimalFlag": ("bool", "cell"),
    "numberFlag": ("bool", "cell"), "proofDepth": ("int", "cell"), "jj_scanpos": ("Tok", "cell"),
    "jj_lastpos": ("Tok", "cell"), "jj_gen": ("int", "cell"), "jj_la": ("int", "cell"),
    "lookingAhead": ("bool", "cell"), "jj_semLA": ("bool", "cell"),
}
FIELD_ALIAS = {"jj_semLA": "jj_sem_la", "lookingAhead": "looking_ahead", "FairnessHook": "fairness_hook",
               "lastOp": "last_op", "proofDepth": "proof_depth", "decimalFlag": "decimal_flag",
               "numberFlag": "number_flag"}

# Chamadas em objetos nomeados: (objeto, método) -> (nome Rust, retorno, falível).
OBJ_CALLS = {
    ("OperatorStack", "pushOnStack"): ("os_push_on_stack", "void", False),
    ("OperatorStack", "reduceStack"): ("os_reduce_stack", "void", True),
    ("OperatorStack", "finalReduce"): ("os_final_reduce", "N", True),
    ("OperatorStack", "newStack"): ("os_new_stack", "void", False),
    ("OperatorStack", "popStack"): ("os_pop_stack", "void", False),
    ("OperatorStack", "size"): ("os_size", "int", False),
    ("OperatorStack", "preInEmptyTop"): ("os_pre_in_empty_top", "bool", False),
    ("OperatorStack", "isWellReduced"): ("os_is_well_reduced", "bool", False),
    ("OperatorStack", "reduceRecord"): ("os_reduce_record", "void", True),
    ("OperatorStack", "popCurrentTop"): ("os_pop_current_top", "void", False),
    ("BStack", "aboveReference"): ("bs_above_reference", "bool", False),
    ("BStack", "onReference"): ("bs_on_reference", "bool", False),
    ("BStack", "newReference"): ("bs_new_reference", "void", False),
    ("BStack", "popReference"): ("bs_pop_reference", "void", False),
    ("Operators", "getOperator"): ("get_operator", "Op", False),
    ("Assert", "check"): ("assert_check", "void", False),
    ("token_source", "SwitchTo"): ("switch_to", "void", False),
}


class Scope:
    def __init__(self):
        self.frames = [{}]

    def push(self):
        self.frames.append({})

    def pop(self):
        self.frames.pop()

    def declare(self, name, rtype):
        self.frames[-1][name] = rtype

    def lookup(self, name):
        for frame in reversed(self.frames):
            if name in frame:
                return frame[name]
        return None


class ExpressionMixin:
    """Traduz um método por vez. `consts` são os nomes de constantes Java (tokens e N_*)."""

    def __init__(self, consts, productions, sets):
        self.consts = consts
        self.productions = productions      # nome Java -> tipo de retorno ('N', 'Tok', 'void')
        self.sets = sets                    # tupla de rótulos -> nome do conjunto
        self.scope = Scope()
        self.lines = []
        self.depth = 1
        self.ret = "void"
        self.targets = []                   # pilha de alvos de `break`
        self.switch_counter = 0
        self.method = ""

    # ---------- saída ----------
    def out(self, text):
        self.lines.append("    " * self.depth + text)

    def fail(self, line, message):
        raise JavaError(f"{self.method}, linha {line}: {message}")

    # ---------- expressões ----------
    def ex(self, e, line=0):
        """(código, tipo); identificadores de String/Arr leem com `.clone()`."""
        code, kind = self.ex_ref(e, line)
        if e[0] == "id" and kind in ("String", "Arr") and self.scope.lookup(e[1]) is not None:
            code += ".clone()"
        return code, kind

    def ex_ref(self, e, line=0):
        tag = e[0]
        if tag == "num":
            return e[1], "int"
        if tag == "str":
            return self.string_literal(e[1]), "String"
        if tag == "chr":
            return e[1], "char"
        if tag == "paren":
            code, kind = self.ex(e[1], line)
            return f"({code})", kind
        if tag == "id":
            return self.identifier(e[1], line)
        if tag == "field":
            return self.field_read(e, line)
        if tag == "index":
            return self.index_read(e, line)
        if tag == "call":
            return self.call(e, line)
        if tag == "bin":
            return self.binary(e, line)
        if tag == "un":
            code, kind = self.ex(e[2], line)
            return f"{e[1]}{code}", kind
        if tag == "cond":
            c, _ = self.ex(e[1], line)
            a, ka = self.ex(e[2], line)
            b, _ = self.ex(e[3], line)
            return f"if {c} {{ {a} }} else {{ {b} }}", ka
        if tag == "cast":
            return self.cast(e, line)
        if tag == "new":
            return self.construct(e, line)
        if tag == "newarr":
            return self.new_array(e, line)
        if tag == "assign":
            self.fail(line, "atribuição dentro de expressão")
        self.fail(line, f"expressão não suportada: {tag}")

    def string_literal(self, text):
        return f'{text}.to_string()'

    def identifier(self, name, line):
        local = self.scope.lookup(name)
        if local is not None:
            return snake(name), local
        if name == "null":
            return "NULL", "null"
        if name == "true" or name == "false":
            return name, "bool"
        if name == "emptyString":
            return "String::new()", "String"
        if name == "At":
            return '"@".to_string()', "String"
        if name == "FcnOp":
            return "self.fcn_op()", "Op"
        if name in FIELDS:
            kind, style = FIELDS[name]
            alias = FIELD_ALIAS.get(name, snake(name))
            if style == "cell":
                return f"self.{alias}.get()", kind
            return f"self.{alias}()", kind
        if name in self.consts:
            return name, "int"
        self.fail(line, f"identificador desconhecido: {name}")

    def field_read(self, e, line):
        _, obj, name = e
        if obj[0] == "field" and obj[1] == ("id", "TLAConstants") or obj == ("id", "TLAConstants"):
            return f'"{name}".to_string()', "String"
        if obj[0] == "field" and obj[1][0] == "id" and obj[1][1] == "TLAConstants":
            return f'"{name}".to_string()', "String"
        code, kind = self.ex_ref(obj, line)
        if name == "length" and kind == "Arr":
            return f"{code}.len()", "int"
        if kind == "N":
            table = {"image": ("n_image", "String"), "kind": ("n_kind", "int"),
                     "originalImage": ("n_original_image", "String"), "zero": ("n_zero", "Arr"),
                     "one": ("n_one", "Arr"), "location": ("n_location_all", "Loc4")}
            if name in table:
                method, rtype = table[name]
                return f"self.{method}({code})", rtype
        if kind == "Tok":
            table = {"kind": "tk_kind", "image": "tk_image", "beginLine": "tk_begin_line",
                     "beginColumn": "tk_begin_column", "endLine": "tk_end_line",
                     "endColumn": "tk_end_column"}
            if name in table:
                return f"self.{table[name]}({code})", "String" if name == "image" else "int"
        self.fail(line, f"campo desconhecido {name} em {kind}")

    def index_read(self, e, line):
        _, base, idx = e
        if base[0] == "field" and base[2] == "location":
            node, _ = self.ex_ref(base[1], line)
            i, _ = self.ex(idx, line)
            return f"self.n_location({node}, {i})", "int"
        code, kind = self.ex_ref(base, line)
        i, _ = self.ex(idx, line)
        if kind == "Arr":
            return f"{code}.get({i})", "N"
        self.fail(line, f"índice em tipo {kind}")

    def cast(self, e, line):
        _, target, inner = e
        code, kind = self.ex(inner, line)
        if kind == "null":
            if JAVA_TYPE.get(target) == "Arr":
                return "Arr::null()", "Arr"
            return DEFAULT[JAVA_TYPE[target]], JAVA_TYPE[target]
        return code, JAVA_TYPE.get(target, kind)

    def binary(self, e, line):
        _, op, left, right = e
        l, kl = self.ex(left, line)
        r, kr = self.ex(right, line)
        if op in ("==", "!="):
            return self.equality(op, l, kl, r, kr, line), "bool"
        if op == "+" and "String" in (kl, kr):
            return f'format!("{{}}{{}}", {l}, {r})', "String"
        if op in ("&&", "||"):
            return f"{l} {op} {r}", "bool"
        if op in ("<", ">", "<=", ">="):
            return f"{l} {op} {r}", "bool"
        return f"({l} {op} {r})", "int"

    def equality(self, op, l, kl, r, kr, line):
        negate = "!" if op == "!=" else ""
        for a, ka, b, kb in ((l, kl, r, kr), (r, kr, l, kl)):
            if kb == "null":
                if ka == "N":
                    return f"{negate}{a}.is_null()".replace("!" + a, "!" + a)
                if ka == "Tok":
                    return f"{a} {op} NULL_TOK"
                if ka == "Arr":
                    return f"{negate}{a}.is_null()"
                if ka in ("Op", "MN", "Obj", "Sel"):
                    return f"{a}.is_{'some' if negate else 'none'}()"
                self.fail(line, f"comparação com null de tipo {ka}")
        if kl == "Op" and kr == "Op":
            return f"{negate}op_same(&{l}, &{r})"
        return f"{l} {op} {r}"

    # ---------- chamadas ----------
    def args(self, args, line):
        return [self.ex(a, line) for a in args]

    def call(self, e, line):
        _, recv, name, args, cline = e
        line = cline or line
        if recv is None:
            return self.call_this(name, args, line)
        if recv[0] == "id" and self.scope.lookup(recv[1]) is None and recv[1] not in FIELDS:
            return self.call_object(recv[1], name, args, line)
        if recv[0] == "call" and recv[1] == ("id", "OperatorStack") and recv[2] == "topOfStack" and name == "getNode":
            return "self.os_top_node()", "N"
        if name == "toString" and recv[0] == "call" and recv[2] == "getLocation":
            node, _ = self.ex_ref(recv[1], line)
            return f"self.n_location_string({node})", "String"
        code, kind = self.ex_ref(recv, line)
        if kind == "N":
            if name in ("getImage", "getUS"):
                return f"self.n_image({code})", "String"
            if name == "getKind":
                return f"self.n_kind({code})", "int"
            if name == "isKind":
                k, _ = self.ex(args[0], line)
                return f"self.n_is_kind({code}, {k})", "bool"
            if name in ("heirs", "getHeirs"):
                return f"self.n_heirs({code})", "Arr"
            if name == "setKind":
                k, _ = self.ex(args[0], line)
                return f"self.n_set_kind({code}, {k})", "void"
        if kind == "Op" and name == "getIdentifier":
            return f"op_identifier(&{code})", "String"
        if kind == "String":
            if name == "equals":
                a, _ = self.ex(args[0], line)
                return f"({code} == {a})", "bool"
            if name == "substring":
                a, _ = self.ex(args[0], line)
                b, _ = self.ex(args[1], line)
                return f"java_substring(&{code}, {a}, {b})", "String"
            if name == "toString":
                return code, "String"
        self.fail(line, f"chamada desconhecida {name} em {kind}")

    def call_this(self, name, args, line):
        if name in self.productions:
            ret = self.productions[name]
            fallible = True
        elif name in THIS_METHODS:
            ret, fallible = THIS_METHODS[name]
        elif name.startswith("jj_2_") or name.startswith("jj_3"):
            ret, fallible = "bool", True
        else:
            self.fail(line, f"método desconhecido: {name}")
        converted = [c for c, _ in self.args(args, line)]
        suffix = "?" if fallible else ""
        return f"self.{snake(name)}({', '.join(converted)}){suffix}", ret

    def call_object(self, obj, name, args, line):
        if obj == "UniqueString" and name == "uniqueStringOf":
            return self.ex(args[0], line)
        if obj == "PErrors" and name == "push":
            return self.push_error(args[0], line), "void"
        if obj == "internals":
            return self.internals(name, args, line), "void"
        key = (obj, name)
        if key not in OBJ_CALLS:
            self.fail(line, f"chamada desconhecida {obj}.{name}")
        method, ret, fallible = OBJ_CALLS[key]
        if key == ("Assert", "check"):
            return f'self.assert_check({self.ex(args[0], line)[0]}, "{args[1][2]}")', "void"
        converted = []
        for a in args:
            code, kind = self.ex(a, line)
            if kind == "null":
                code = "None" if key == ("OperatorStack", "pushOnStack") and len(converted) == 1 else "N::NULL"
            converted.append(code)
        if key == ("OperatorStack", "pushOnStack") and args[1] == ("id", "null"):
            converted[1] = "None"
        suffix = "?" if fallible else ""
        return f"self.{method}({', '.join(converted)}){suffix}", ret

    def push_error(self, arg, line):
        if arg[0] != "new" or arg[1] != "ParseError":
            self.fail(line, "PErrors.push espera new ParseError(...)")
        args = [self.ex(a, line)[0] for a in arg[2]]
        if len(args) == 1:
            return f"self.push_parse_error({args[0]}, None)"
        return f"self.push_parse_error({args[0]}, Some({args[1]}))"

    def internals(self, name, args, line):
        if name == "push":
            if args[0] == ("id", "null"):
                return "self.internals_push(None)"
            return f"self.internals_push(Some({self.ex(args[0], line)[0]}))"
        self.fail(line, f"internals.{name}")

    # ---------- construção ----------
    def construct(self, e, line):
        _, cls, args, cline = e
        if cls != "SyntaxTreeNode":
            self.fail(cline, f"new {cls}")
        parts = [self.ex(a, cline) for a in args]
        kinds = tuple("MN" if (a == ("id", "mn")) else k for a, (_, k) in zip(args, parts))
        codes = [c for c, _ in parts]
        shapes = {
            ("MN", "Tok"): "stn_token",
            ("MN", "int", "Tok"): "stn_kind_token",
            ("MN", "int", "Arr"): "stn_kind_arr",
            ("int", "Arr"): "stn_kind_arr_nofn",
            ("MN", "int", "N", "Arr"): "stn_kind_n_arr",
            ("MN", "int", "Arr", "Arr"): "stn_kind_arr_arr",
            ("int", "N", "N"): "stn_kind_n_n",
            ("int", "N", "N", "N"): "stn_kind_n_n_n",
            ("MN", "int", "N", "null"): "stn_kind_n_arr",
        }
        # `(SyntaxTreeNode[]) null` já vem como Arr; `null` solto é N
        if kinds not in shapes:
            self.fail(cline, f"construtor de SyntaxTreeNode com argumentos {kinds}")
        return f"self.{shapes[kinds]}({', '.join(codes)})", "N"

    def new_array(self, e, line):
        _, cls, dims, init = e
        if cls != "SyntaxTreeNode":
            self.fail(line, f"new {cls}[]")
        if init is not None:
            items = ", ".join(self.ex(i, line)[0] for i in init)
            return f"Arr::from_vec(vec![{items}])", "Arr"
        size, _ = self.ex(dims[0], line)
        return f"Arr::new({size})", "Arr"
