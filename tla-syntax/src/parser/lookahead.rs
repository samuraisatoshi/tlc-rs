//! A maquinaria do JavaCC que o código gerado usa: leitura e consumo de tokens, lookahead
//! sintático (`jj_2_N`, `jj_scan_token`, `jj_save`) e o relatório de erro (`generateParseException`
//! e o rescan que descobre quantos tokens a mensagem deve mostrar).
//!
//! Derivado do gerado `TLAplusParser.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b), linhas
//! 11780-12075. Licença MIT do original: veja NOTICE.

use super::fail::{Fail, PResult, ParseExc, Special};
use super::generated::la1_tables::JJ_LA1;
use super::handles::Tok;
use super::state::{JjCall, Parser, LA1_POINTS, LOOKAHEAD_CALLS};

const TOKEN_KINDS: usize = 237;

impl Parser {
    /// O token depois de `token`, pedindo-o ao léxico se ainda não veio (`token.next`).
    pub(crate) fn next_of(&self, token: Tok) -> PResult<Tok> {
        assert!(token >= 0, "NullPointerException: token nulo");
        let next = token + 1;
        self.ts.borrow_mut().ensure(next as usize)?;
        Ok(next)
    }

    /// `jj_ntk()` / `jj_ntk`: a espécie do próximo token, em cache até o próximo consumo.
    pub(crate) fn ntk(&self) -> PResult<i32> {
        if self.jj_ntk.get() == -1 {
            let next = self.next_of(self.cur.get())?;
            self.jj_ntk.set(self.tk_kind(next));
        }
        Ok(self.jj_ntk.get())
    }

    /// `getToken(index)`: o token `index` posições à frente do atual (ou do ponto do lookahead).
    pub(crate) fn get_token(&self, index: i32) -> PResult<Tok> {
        let mut token = if self.looking_ahead.get() {
            self.jj_scanpos.get()
        } else {
            self.cur.get()
        };
        for _ in 0..index {
            token = self.next_of(token)?;
        }
        Ok(token)
    }

    /// `jj_consume_token(kind)`: consome o próximo token se for da espécie pedida; senão devolve
    /// a `ParseException` do JavaCC.
    pub(crate) fn jj_consume_token(&self, kind: i32) -> PResult<Tok> {
        let old = self.cur.get();
        let next = self.next_of(old)?;
        self.cur.set(next);
        self.jj_ntk.set(-1);
        if self.tk_kind(next) == kind {
            self.jj_gen.set(self.jj_gen.get() + 1);
            return Ok(next);
        }
        self.cur.set(old);
        self.jj_kind.set(kind);
        Err(self.generate_parse_exception())
    }

    /// `jj_scan_token(kind)`: o passo do lookahead sintático. Devolve `true` se o token não é o
    /// esperado; falha com `LaSuccess` quando o lookahead pedido se completa.
    pub(crate) fn jj_scan_token(&self, kind: i32) -> PResult<bool> {
        let scan = self.jj_scanpos.get();
        if scan == self.jj_lastpos.get() {
            self.jj_la.set(self.jj_la.get() - 1);
            let next = self.next_of(scan)?;
            self.jj_scanpos.set(next);
            self.jj_lastpos.set(next);
        } else {
            self.jj_scanpos.set(scan + 1);
        }
        let scan = self.jj_scanpos.get();
        if self.jj_rescan.get() && scan >= self.cur.get() {
            self.jj_add_error_token(kind, scan - self.cur.get());
        }
        if self.tk_kind(scan) != kind {
            return Ok(true);
        }
        if self.jj_la.get() == 0 && scan == self.jj_lastpos.get() {
            return Err(Fail::LaSuccess);
        }
        Ok(false)
    }

    /// `jj_2_N(xla)`: o lookahead sintático de `xla` tokens, que roda `scan` (a rotina `jj_3_N`).
    /// `true` se a alternativa casa. O `jj_save` do `finally` roda mesmo se houver erro léxico.
    pub(crate) fn jj_2(
        &self,
        xla: i32,
        index: usize,
        scan: impl FnOnce(&Parser) -> PResult<bool>,
    ) -> PResult<bool> {
        self.jj_la.set(xla);
        self.jj_lastpos.set(self.cur.get());
        self.jj_scanpos.set(self.cur.get());
        let outcome = match scan(self) {
            Ok(failed) => Ok(!failed),
            Err(Fail::LaSuccess) => Ok(true),
            Err(other) => Err(other),
        };
        self.jj_save(index, xla);
        outcome
    }

    fn jj_save(&self, index: usize, xla: i32) {
        let mut all = self.jj_calls.borrow_mut();
        let calls = &mut all[index];
        let mut at = 0;
        while calls[at].gen > self.jj_gen.get() {
            if at + 1 == calls.len() {
                calls.push(JjCall::default());
                at += 1;
                break;
            }
            at += 1;
        }
        calls[at] = JjCall {
            gen: self
                .jj_gen
                .get()
                .wrapping_add(xla)
                .wrapping_sub(self.jj_la.get()),
            first: self.cur.get(),
            arg: xla,
        };
    }

    fn jj_add_error_token(&self, kind: i32, pos: i32) {
        if pos >= 100 {
            return;
        }
        let mut state = self.expected.borrow_mut();
        if pos == state.end_pos + 1 {
            let at = state.end_pos as usize;
            state.last_tokens[at] = kind;
            state.end_pos += 1;
        } else if state.end_pos != 0 {
            let entry: Vec<i32> = state.last_tokens[..state.end_pos as usize].to_vec();
            if !state.entries.contains(&entry) {
                state.entries.push(entry);
            }
            if pos != 0 {
                state.end_pos = pos;
                state.last_tokens[pos as usize - 1] = kind;
            }
        }
    }

    /// `jj_rescan_token()`: repete os lookaheads lembrados, agora anotando os tokens vistos.
    fn jj_rescan_token(&self) -> PResult<()> {
        self.jj_rescan.set(true);
        for index in 0..LOOKAHEAD_CALLS {
            let calls = self.jj_calls.borrow()[index].clone();
            for call in calls {
                if call.gen > self.jj_gen.get() {
                    self.jj_la.set(call.arg);
                    self.jj_lastpos.set(call.first);
                    self.jj_scanpos.set(call.first);
                    match self.jj_3_dispatch(index) {
                        Ok(_) => {}
                        Err(Fail::LaSuccess) => break,
                        Err(other) => return Err(other),
                    }
                }
            }
        }
        self.jj_rescan.set(false);
        Ok(())
    }

    /// `generateParseException()`: monta as sequências esperadas e a `ParseException`. Um erro
    /// léxico durante o rescan toma o lugar dela.
    pub(crate) fn generate_parse_exception(&self) -> Fail {
        match self.build_parse_exception() {
            Ok(exception) => Fail::Parse(exception),
            Err(other) => other,
        }
    }

    fn build_parse_exception(&self) -> PResult<ParseExc> {
        self.expected.borrow_mut().entries.clear();
        let mut wanted = vec![false; 256];
        if self.jj_kind.get() >= 0 {
            wanted[self.jj_kind.get() as usize] = true;
            self.jj_kind.set(-1);
        }
        for point in 0..LA1_POINTS {
            if self.jj_la1[point].get() == self.jj_gen.get() {
                for (word, table) in JJ_LA1.iter().enumerate() {
                    for bit in 0..32 {
                        if table[point] & (1 << bit) != 0 {
                            wanted[32 * word + bit] = true;
                        }
                    }
                }
            }
        }
        for (kind, &yes) in wanted.iter().enumerate().take(TOKEN_KINDS) {
            if yes {
                self.expected.borrow_mut().entries.push(vec![kind as i32]);
            }
        }
        self.expected.borrow_mut().end_pos = 0;
        self.jj_rescan_token()?;
        self.jj_add_error_token(0, 0);
        Ok(ParseExc {
            special: Some(Special {
                current: self.cur.get(),
                expected: self.expected.borrow().entries.clone(),
            }),
            message: String::new(),
        })
    }
}
