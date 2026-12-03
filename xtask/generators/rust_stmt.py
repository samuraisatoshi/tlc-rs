"""Instruções do emissor Rust do gerador do parser do tla-rs (card CD-TLARS-003): declarações,
atribuições, `if`, laços, `switch` e `return`/`throw`. Usa as expressões de `rust_expr`."""
from java_parse import JavaError
from rust_expr import DEFAULT, FIELDS, FIELD_ALIAS, JAVA_TYPE, RUST_TYPE, SET_MIN, snake


class StatementMixin:
    # ---------- instruções ----------
    def statements(self, stmts):
        for s in stmts:
            self.statement(s)

    def statement(self, s):
        tag = s[0]
        if tag == "block":
            self.scope.push()
            self.statements(s[1])
            self.scope.pop()
        elif tag == "empty":
            pass
        elif tag == "decl":
            self.declaration(s)
        elif tag == "expr":
            self.expression_statement(s)
        elif tag == "if":
            self.if_statement(s)
        elif tag == "while":
            self.while_statement(s)
        elif tag == "dowhile":
            self.do_while(s)
        elif tag == "for":
            self.for_statement(s)
        elif tag == "return":
            self.return_statement(s)
        elif tag == "throw":
            self.throw_statement(s)
        elif tag == "break":
            self.break_statement(s)
        elif tag == "switch":
            self.switch_statement(s)
        else:
            raise JavaError(f"{self.method}: instrução não suportada: {tag}")

    def declaration(self, s):
        _, line, items = s
        for name, jtype, init in items:
            rtype = JAVA_TYPE.get(jtype)
            if rtype is None:
                self.fail(line, f"tipo local desconhecido: {jtype}")
            if init is None:
                value = DEFAULT[rtype]
            elif init[0] == "arrinit":
                value = "Arr::from_vec(vec![" + ", ".join(self.ex(i, line)[0] for i in init[1]) + "])"
            else:
                value, kind = self.ex(init, line)
                if kind == "null":
                    value = DEFAULT[rtype]
            self.scope.declare(name, rtype)
            self.out(f"let mut {snake(name)}: {RUST_TYPE[rtype]} = {value};")

    def expression_statement(self, s):
        _, line, e = s
        if e[0] == "assign":
            return self.assignment(e, line)
        if e[0] in ("postinc", "preinc"):
            target, _ = self.ex_ref(e[2], line)
            self.out(f"{target} {'+=' if e[1] == '++' else '-='} 1;")
            return
        code, kind = self.ex_ref(e, line)
        self.out(f"{code};")

    def assignment(self, e, line):
        _, op, left, right = e
        value, vkind = self.ex(right, line)
        lt = left[0]
        if lt == "id":
            name = left[1]
            local = self.scope.lookup(name)
            if local is not None:
                if vkind == "null":
                    value = DEFAULT[local]
                self.out(f"{snake(name)} {op} {value};")
                return
            if name in FIELDS:
                kind, style = FIELDS[name]
                alias = FIELD_ALIAS.get(name, snake(name))
                if vkind == "null":
                    value = DEFAULT[kind]
                if style == "cell":
                    self.out(f"self.{alias}.set({value});")
                else:
                    self.out(f"self.set_{alias}({value});")
                return
            self.fail(line, f"atribuição a identificador desconhecido: {name}")
        if lt == "index":
            base = left[1]
            idx, _ = self.ex(left[2], line)
            if base == ("id", "jj_la1"):
                self.out(f"self.jj_la1[{idx} as usize].set({value});")
                return
            code, kind = self.ex_ref(base, line)
            if kind != "Arr":
                self.fail(line, f"atribuição indexada em {kind}")
            if vkind == "null":
                value = "N::NULL"
            self.out(f"{code}.set({idx}, {value});")
            return
        if lt == "field":
            obj, name = left[1], left[2]
            code, kind = self.ex_ref(obj, line)
            if kind == "N":
                setter = {"image": "n_set_image", "kind": "n_set_kind",
                          "originalImage": "n_set_original_image"}.get(name)
                if setter:
                    self.out(f"self.{setter}({code}, {value});")
                    return
            if kind == "Tok" and name == "kind":
                self.out(f"self.tk_set_kind({code}, {value});")
                return
            self.fail(line, f"atribuição a campo {name} de {kind}")
        self.fail(line, f"atribuição a {lt}")

    def condition(self, cond, line=0):
        code, kind = self.ex(cond, line)
        if kind != "bool":
            self.fail(line, f"condição de tipo {kind}")
        return code

    def if_statement(self, s):
        _, cond, then, other = s
        if cond == ("id", "true"):
            self.statement(then)
            return
        self.out(f"if {self.condition(cond)} {{")
        self.depth += 1
        self.scope.push()
        self.statement(then)
        self.scope.pop()
        self.depth -= 1
        while other is not None and other[0] == "if" and other[1] != ("id", "true"):
            self.out(f"}} else if {self.condition(other[1])} {{")
            self.depth += 1
            self.scope.push()
            self.statement(other[2])
            self.scope.pop()
            self.depth -= 1
            other = other[3]
        if other is not None:
            self.out("} else {")
            self.depth += 1
            self.scope.push()
            self.statement(other)
            self.scope.pop()
            self.depth -= 1
        self.out("}")

    def while_statement(self, s):
        _, label, cond, body = s
        rust_label = f"'{label}: " if label else ""
        if cond == ("id", "true"):
            self.out(f"{rust_label}loop {{")
        else:
            self.out(f"{rust_label}while {self.condition(cond)} {{")
        self.targets.append(("loop", label))
        self.depth += 1
        self.scope.push()
        self.statement(body)
        self.scope.pop()
        self.depth -= 1
        self.targets.pop()
        self.out("}")

    def do_while(self, s):
        _, body, cond = s
        text = repr(s)
        if "internals" in text and "pop" in text:
            self.out("self.internals_pop_to_marker();")
            return
        self.out("loop {")
        self.targets.append(("loop", None))
        self.depth += 1
        self.statement(body)
        self.out(f"if !({self.condition(cond)}) {{ break; }}")
        self.depth -= 1
        self.targets.pop()
        self.out("}")

    def for_statement(self, s):
        _, init, cond, step, body = s
        self.scope.push()
        self.out("{")
        self.depth += 1
        self.statement(init)
        self.out(f"while {self.condition(cond)} {{")
        self.targets.append(("loop", None))
        self.depth += 1
        self.statement(body)
        self.expression_statement(("expr", 0, step))
        self.depth -= 1
        self.targets.pop()
        self.out("}")
        self.depth -= 1
        self.out("}")
        self.scope.pop()

    def return_statement(self, s):
        _, line, value = s
        if self.ret == "void":
            self.out("return Ok(());" if value is None else self.fail(line, "return com valor em void"))
            return
        code, kind = self.ex(value, line)
        if kind == "null":
            code = DEFAULT[self.ret]
        self.out(f"return Ok({code});")

    def throw_statement(self, s):
        _, line, value = s
        if value[0] == "new" and value[1] == "Error":
            return  # `Missing return statement in function`: o corpo já termina em return
        if value[0] == "new" and value[1] == "ParseException":
            message = self.ex(value[2][0], line)[0] if value[2] else '"".to_string()'
            self.out(f"return Err(Fail::parse_message({message}));")
            return
        if value[0] == "id":
            self.out(f"return Err({snake(value[1])});")
            return
        self.fail(line, "throw não suportado")

    def break_statement(self, s):
        label = s[1]
        if label:
            self.out(f"break '{label};")
            return
        target = self.targets[-1] if self.targets else None
        if target is None:
            raise JavaError(f"{self.method}: break sem alvo")
        if target[0] == "loop":
            self.out("break;")
        else:
            target[2]["used"] = True
            self.out(f"break '{target[1]};")

    def switch_statement(self, s):
        _, line, scrutinee, arms = s
        self.switch_counter += 1
        rust_label = f"sw{self.switch_counter}"
        flags = {"used": False}
        mark = len(self.lines)
        self.targets.append(("switch", rust_label, flags))
        inner = scrutinee
        while inner[0] == "paren":
            inner = inner[1]
        if inner[0] == "cond" and inner[2][0] == "call" and inner[2][2] == "jj_ntk":
            head = "self.ntk()?"
        else:
            head = self.ex(scrutinee, line)[0]
        self.out(f"match {head} {{")
        self.depth += 1
        has_default = False
        for labels, body in arms:
            self.out(self.arm_pattern(labels) + " => {")
            if None in labels:
                has_default = True
            self.depth += 1
            self.scope.push()
            tail = body[:-1] if body and body[-1][0] == "break" and body[-1][1] is None else body
            self.statements(tail)
            self.scope.pop()
            self.depth -= 1
            self.out("}")
        if not has_default:
            self.out("_ => {}")
        self.depth -= 1
        self.out("}")
        self.targets.pop()
        if flags["used"]:
            self.lines.insert(mark, "    " * self.depth + f"'{rust_label}: {{")
            for i in range(mark + 1, len(self.lines)):
                self.lines[i] = "    " + self.lines[i]
            self.out("}")

    def arm_pattern(self, labels):
        if None in labels:
            return "_"
        names = []
        for label in labels:
            if label[0] == "id":
                if label[1] not in self.consts:
                    raise JavaError(f"{self.method}: rótulo desconhecido {label[1]}")
                names.append(label[1])
            elif label[0] == "num":
                names.append(label[1])
            else:
                raise JavaError(f"{self.method}: rótulo não suportado {label}")
        if len(names) >= SET_MIN:
            key = tuple(names)
            name = self.sets.setdefault(key, f"SET_{len(self.sets)}")
            return f"k if {name}.contains(&k)"
        return " | ".join(names)
