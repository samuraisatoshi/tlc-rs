"""Emissor Rust do gerador do parser do tla-rs (card CD-TLARS-003): junta as expressões
(`rust_expr`) e as instruções (`rust_stmt`) e traduz um método inteiro por vez."""
from java_parse import JavaError  # noqa: F401
from rust_expr import JAVA_TYPE, ExpressionMixin, Scope, snake  # noqa: F401
from rust_stmt import StatementMixin


class Emitter(ExpressionMixin, StatementMixin):
    """Traduz um método por vez. `consts` são os nomes de constantes Java (tokens e N_*)."""

    def method_body(self, name, ret, params, body):
        """Traduz um método inteiro; devolve as linhas. `ret`: 'N', 'Tok', 'void' ou 'bool'."""
        self.method = name
        self.lines = []
        self.depth = 1
        self.ret = ret
        self.scope = Scope()
        self.targets = []
        for jtype, pname in params:
            self.scope.declare(pname, JAVA_TYPE[jtype])
        self.statements(body[1])
        return self.lines
