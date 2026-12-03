"""Analisador do subconjunto de Java que o JavaCC gera em TLAplusParser.java (tag v1.7.4).

Faz parte do gerador do parser do tla-rs (card CD-TLARS-003). Só reconhece o que o arquivo
pinado usa: laços e `switch` sobre `jj_ntk`, ações com chamadas, atribuições e `new`. Qualquer
construção fora disso é erro com a linha do fonte, nunca ignorada.

Os nós das árvores são tuplas `(rótulo, ...)`; a linha do fonte vai nas declarações, nas
instruções de expressão e nas chamadas, para diagnóstico.
"""
import re

TOKEN_RE = re.compile(
    r"""
  (?P<ws>\s+)
 |(?P<lc>//[^\n]*)
 |(?P<bc>/\*.*?\*/)
 |(?P<str>"(?:[^"\\\n]|\\.)*")
 |(?P<chr>'(?:[^'\\\n]|\\.)+')
 |(?P<num>0[xX][0-9a-fA-F]+|\d+)
 |(?P<id>[A-Za-z_$][A-Za-z_0-9$]*)
 |(?P<op>>>>=|<<=|>>=|\.\.\.|==|!=|<=|>=|&&|\|\||\+\+|--|\+=|-=|\*=|/=|->|[{}()\[\];,.<>=!~?:+\-*/&|^%@])
""",
    re.X | re.S,
)

TYPE_NAMES = {
    "int", "boolean", "String", "Token", "SyntaxTreeNode", "TreeNode", "UniqueString", "Operator",
    "Object", "OSelement", "char", "long",
}

MODIFIERS = {"final", "public", "private", "static", "protected"}


class JavaError(Exception):
    pass


def tokenize(source):
    """Lista de (tipo, texto, linha), sem espaços e comentários."""
    tokens = []
    position = 0
    line = 1
    while position < len(source):
        match = TOKEN_RE.match(source, position)
        if not match:
            raise JavaError(f"linha {line}: caractere inesperado {source[position]!r}")
        kind = match.lastgroup
        text = match.group()
        if kind not in ("ws", "lc", "bc"):
            tokens.append((kind, text, line))
        line += text.count("\n")
        position = match.end()
    return tokens


class Cursor:
    def __init__(self, tokens):
        self.tokens = tokens
        self.index = 0

    def peek(self, offset=0):
        i = self.index + offset
        return self.tokens[i] if i < len(self.tokens) else ("eof", "", -1)

    def text(self, offset=0):
        return self.peek(offset)[1]

    def line(self):
        return self.peek()[2]

    def next(self):
        token = self.peek()
        self.index += 1
        return token

    def accept(self, text):
        if self.text() == text:
            self.index += 1
            return True
        return False

    def expect(self, text):
        if self.text() != text:
            raise JavaError(f"linha {self.line()}: esperava {text!r}, achei {self.text()!r}")
        self.index += 1

    def ident(self):
        kind, text, line = self.next()
        if kind != "id":
            raise JavaError(f"linha {line}: esperava identificador, achei {text!r}")
        return text


def split_members(tokens):
    """Os membros no nível 1 da classe: lista de (índice inicial, índice final exclusivo)."""
    start = next(i for i, t in enumerate(tokens) if t[1] == "class")
    i = next(k for k in range(start, len(tokens)) if tokens[k][1] == "{") + 1
    members = []
    begin = i
    depth = 0
    while i < len(tokens):
        text = tokens[i][1]
        if text == "{":
            depth += 1
        elif text == "}":
            if depth == 0:
                break
            depth -= 1
            if depth == 0:
                members.append((begin, i + 1))
                begin = i + 1
        elif text == ";" and depth == 0:
            members.append((begin, i + 1))
            begin = i + 1
        i += 1
    return members


def parse_method_header(tokens, begin, end):
    """Devolve (nome, tipo de retorno, parâmetros, índice da `{`) ou None se não for método."""
    i = begin
    while i < end:
        text = tokens[i][1]
        if text in ("=", ";"):
            return None
        if text == "(" and i > begin and tokens[i - 1][0] == "id":
            break
        i += 1
    else:
        return None
    name = tokens[i - 1][1]
    head = [t[1] for t in tokens[begin:i - 1] if t[1] not in MODIFIERS]
    ret = "".join(head) if head else None
    j = i + 1
    params = []
    current = []
    depth = 1
    while True:
        text = tokens[j][1]
        if text == "(":
            depth += 1
        elif text == ")":
            depth -= 1
            if depth == 0:
                break
        if text == "," and depth == 1:
            params.append(current)
            current = []
        else:
            current.append(text)
        j += 1
    if current:
        params.append(current)
    parsed = [("".join(p[:-1]), p[-1]) for p in params]
    while tokens[j][1] != "{":
        if tokens[j][1] == ";":
            return None
        j += 1
    return name, ret, parsed, j


class Parser:
    """Analisa o corpo de um método (da `{` à `}` correspondente)."""

    def __init__(self, tokens):
        self.c = Cursor(tokens)

    # ----- instruções -----
    def block(self):
        self.c.expect("{")
        statements = []
        while self.c.text() != "}":
            statements.append(self.statement())
        self.c.expect("}")
        return ("block", statements)

    def is_declaration(self):
        c = self.c
        if c.peek()[0] != "id" or c.text() not in TYPE_NAMES:
            return False
        i = 1
        while c.text(i) == "[" and c.text(i + 1) == "]":
            i += 2
        return c.peek(i)[0] == "id"

    def type_name(self):
        name = self.c.ident()
        dims = 0
        while self.c.text() == "[" and self.c.text(1) == "]":
            self.c.index += 2
            dims += 1
        return name + "[]" * dims

    def declaration(self):
        line = self.c.line()
        base = self.type_name()
        items = []
        while True:
            name = self.c.ident()
            dims = 0
            while self.c.text() == "[" and self.c.text(1) == "]":
                self.c.index += 2
                dims += 1
            init = None
            if self.c.accept("="):
                init = self.initializer()
            items.append((name, base + "[]" * dims, init))
            if not self.c.accept(","):
                break
        self.c.expect(";")
        return ("decl", line, items)

    def initializer(self):
        if self.c.text() == "{":
            self.c.next()
            items = []
            while self.c.text() != "}":
                items.append(self.expression())
                if not self.c.accept(","):
                    break
            self.c.expect("}")
            return ("arrinit", items)
        return self.expression()

    def statement(self):
        c = self.c
        text = c.text()
        line = c.line()
        if text == "{":
            return self.block()
        if text == ";":
            c.next()
            return ("empty",)
        if text == "if":
            c.next()
            c.expect("(")
            cond = self.expression()
            c.expect(")")
            then = self.statement()
            other = self.statement() if c.accept("else") else None
            return ("if", cond, then, other)
        if text == "while":
            c.next()
            c.expect("(")
            cond = self.expression()
            c.expect(")")
            return ("while", None, cond, self.statement())
        if text == "do":
            c.next()
            body = self.statement()
            c.expect("while")
            c.expect("(")
            cond = self.expression()
            c.expect(")")
            c.expect(";")
            return ("dowhile", body, cond)
        if text == "for":
            c.next()
            c.expect("(")
            init = self.declaration() if self.is_declaration() else self.expression_statement()
            cond = self.expression()
            c.expect(";")
            step = self.expression()
            c.expect(")")
            return ("for", init, cond, step, self.statement())
        if text == "return":
            c.next()
            value = None if c.text() == ";" else self.expression()
            c.expect(";")
            return ("return", line, value)
        if text == "throw":
            c.next()
            value = self.expression()
            c.expect(";")
            return ("throw", line, value)
        if text == "break":
            c.next()
            label = c.ident() if c.peek()[0] == "id" else None
            c.expect(";")
            return ("break", label)
        if text == "switch":
            return self.switch()
        if text == "try":
            return self.try_catch()
        if c.peek()[0] == "id" and c.text(1) == ":" and c.text(2) in ("while", "for"):
            label = c.ident()
            c.next()
            loop = self.statement()
            if loop[0] != "while":
                raise JavaError(f"linha {line}: só `while` rotulado é suportado")
            return ("while", label, loop[2], loop[3])
        if self.is_declaration():
            return self.declaration()
        return self.expression_statement()

    def expression_statement(self):
        line = self.c.line()
        e = self.expression()
        self.c.expect(";")
        return ("expr", line, e)

    def switch(self):
        c = self.c
        line = c.line()
        c.expect("switch")
        c.expect("(")
        scrutinee = self.expression()
        c.expect(")")
        c.expect("{")
        arms = []
        while c.text() != "}":
            labels = []
            while c.text() in ("case", "default"):
                if c.accept("default"):
                    labels.append(None)
                else:
                    c.next()
                    labels.append(self.expression())
                c.expect(":")
            body = []
            while c.text() not in ("case", "default", "}"):
                body.append(self.statement())
            arms.append((labels, body))
        c.expect("}")
        return ("switch", line, scrutinee, arms)

    def try_catch(self):
        c = self.c
        c.expect("try")
        body = self.block()
        c.expect("catch")
        c.expect("(")
        etype = c.ident()
        name = c.ident()
        c.expect(")")
        handler = self.block()
        return ("try", body, etype, name, handler)

    # ----- expressões -----
    def expression(self):
        return self.assignment()

    def assignment(self):
        left = self.ternary()
        if self.c.text() in ("=", "+=", "-=", "*=", "/="):
            op = self.c.next()[1]
            return ("assign", op, left, self.assignment())
        return left

    def ternary(self):
        cond = self.binary(0)
        if self.c.accept("?"):
            a = self.expression()
            self.c.expect(":")
            b = self.ternary()
            return ("cond", cond, a, b)
        return cond

    LEVELS = [["||"], ["&&"], ["==", "!="], ["<", ">", "<=", ">="], ["+", "-"], ["*", "/", "%"]]

    def binary(self, level):
        if level == len(self.LEVELS):
            return self.unary()
        left = self.binary(level + 1)
        while self.c.text() in self.LEVELS[level]:
            op = self.c.next()[1]
            left = ("bin", op, left, self.binary(level + 1))
        return left

    def unary(self):
        c = self.c
        if c.text() in ("!", "-", "+") and c.peek()[0] == "op":
            op = c.next()[1]
            return ("un", op, self.unary())
        if c.text() in ("++", "--"):
            op = c.next()[1]
            return ("preinc", op, self.unary())
        if c.text() == "(" and self.is_cast():
            c.next()
            target = self.type_name()
            c.expect(")")
            return ("cast", target, self.unary())
        return self.postfix(self.primary())

    def is_cast(self):
        c = self.c
        if c.text(1) not in TYPE_NAMES:
            return False
        i = 2
        while c.text(i) == "[" and c.text(i + 1) == "]":
            i += 2
        return c.text(i) == ")" and (c.peek(i + 1)[0] in ("id", "str", "num") or c.text(i + 1) == "(")

    def primary(self):
        c = self.c
        kind, text, line = c.peek()
        if kind == "num":
            c.next()
            return ("num", text)
        if kind == "str":
            c.next()
            return ("str", text)
        if kind == "chr":
            c.next()
            return ("chr", text)
        if text == "(":
            c.next()
            e = self.expression()
            c.expect(")")
            return ("paren", e)
        if text == "new":
            return self.creation()
        if kind == "id":
            c.next()
            if c.text() == "(":
                return ("call", None, text, self.arguments(), line)
            return ("id", text)
        raise JavaError(f"linha {line}: expressão inesperada em {text!r}")

    def arguments(self):
        c = self.c
        c.expect("(")
        args = []
        while c.text() != ")":
            args.append(self.expression())
            if not c.accept(","):
                break
        c.expect(")")
        return args

    def creation(self):
        c = self.c
        line = c.line()
        c.expect("new")
        name = c.ident()
        if c.text() == "[":
            dims = []
            while c.text() == "[":
                c.next()
                if c.text() == "]":
                    c.next()
                    dims.append(None)
                else:
                    dims.append(self.expression())
                    c.expect("]")
            if c.text() == "{":
                return ("newarr", name, dims, self.initializer()[1])
            return ("newarr", name, dims, None)
        return ("new", name, self.arguments(), line)

    def postfix(self, e):
        c = self.c
        while True:
            if c.text() == ".":
                c.next()
                line = c.line()
                name = c.ident()
                if c.text() == "(":
                    e = ("call", e, name, self.arguments(), line)
                else:
                    e = ("field", e, name)
            elif c.text() == "[":
                c.next()
                index = self.expression()
                c.expect("]")
                e = ("index", e, index)
            elif c.text() in ("++", "--"):
                e = ("postinc", c.next()[1], e)
            else:
                return e


def parse_body(tokens, open_index):
    """Analisa o bloco que começa em `tokens[open_index]` (a `{`)."""
    parser = Parser(tokens)
    parser.c.index = open_index
    return parser.block()
