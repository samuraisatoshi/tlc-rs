//! `Changed`: quantas vezes cada variável já foi atribuída nos conjuntos gerados.

use std::collections::BTreeMap;

/// O contador por variável, na ordem em que as variáveis entram na definição de `vars`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    counts: BTreeMap<String, usize>,
    vars: Vec<String>,
}

impl Changed {
    pub fn new(vars: Vec<String>) -> Changed {
        Changed {
            counts: vars.iter().map(|v| (v.clone(), 0)).collect(),
            vars,
        }
    }

    pub fn is_changed(&self, var: &str) -> bool {
        self.counts.get(var).copied().unwrap_or(0) > 0
    }

    /// `Set`: incrementa o contador e devolve o novo valor (0 quando a variável não existe).
    pub fn set(&mut self, var: &str) -> usize {
        match self.counts.get_mut(var) {
            Some(count) => {
                *count += 1;
                *count
            }
            None => 0,
        }
    }

    /// `NumUnchanged()`.
    pub fn num_unchanged(&self) -> usize {
        self.vars.iter().filter(|var| !self.is_changed(var)).count()
    }

    /// `NumUnchanged(c)`.
    pub fn num_unchanged_since(&self, other: &Changed) -> usize {
        self.vars
            .iter()
            .filter(|var| !self.is_changed(var) && other.is_changed(var))
            .count()
    }

    /// `Unchanged()`.
    pub fn unchanged(&self) -> String {
        self.list(None, usize::MAX).join(", ")
    }

    /// `Unchanged(c)`.
    pub fn unchanged_since(&self, other: &Changed) -> String {
        self.list(Some(other), usize::MAX).join(", ")
    }

    /// `Unchanged(ch)`: as linhas da lista, cada uma com no máximo `budget` caracteres.
    pub fn unchanged_lines(&self, budget: usize) -> Vec<String> {
        self.list(None, budget)
    }

    /// `Unchanged(c, ch)`.
    pub fn unchanged_lines_since(&self, other: &Changed, budget: usize) -> Vec<String> {
        self.list(Some(other), budget)
    }

    /// As variáveis que casam com o filtro, quebradas em linhas de até `budget` caracteres.
    /// A linha empurrada conserva o `", "` final, como no `Changed.Unchanged(ch)` do jar.
    fn list(&self, since: Option<&Changed>, budget: usize) -> Vec<String> {
        let mut lines = Vec::new();
        let mut current = String::new();
        let mut have_one = false;
        for var in &self.vars {
            if self.is_changed(var) {
                continue;
            }
            if let Some(other) = since {
                if !other.is_changed(var) {
                    continue;
                }
            }
            if have_one {
                current.push_str(", ");
            } else {
                have_one = true;
            }
            if current.chars().count() + var.chars().count() > budget {
                if !current.is_empty() {
                    lines.push(current.clone());
                }
                current = var.clone();
            } else {
                current.push_str(var);
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
        lines
    }

    /// `Merge`: o maior contador de cada variável.
    pub fn merge(&mut self, other: &Changed) {
        for (var, count) in other.counts.iter() {
            let seen = self.counts.entry(var.clone()).or_insert(0);
            if *count > *seen {
                *seen = *count;
            }
        }
    }

    pub fn vars(&self) -> &[String] {
        &self.vars
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars() -> Vec<String> {
        ["x", "y"].iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn unchanged_lists_only_what_was_not_set() {
        let mut c = Changed::new(vars());
        c.set("x");
        assert_eq!(c.num_unchanged(), 1);
        assert_eq!(c.unchanged(), "y");
        assert!(c.is_changed("x"));
    }

    #[test]
    fn unchanged_since_takes_what_the_other_branch_changed() {
        let mut then = Changed::new(vars());
        then.set("x");
        let els = Changed::new(vars());
        assert_eq!(els.unchanged_since(&then), "x");
        assert_eq!(then.unchanged_since(&els), "");
    }

    #[test]
    fn long_lists_are_broken_by_the_budget() {
        let vars: Vec<String> = ["aaa", "bbb", "ccc"]
            .iter()
            .map(|v| v.to_string())
            .collect();
        let c = Changed::new(vars);
        // O jar empurra a linha com o ", " final: e o que sai no UNCHANGED quebrado.
        assert_eq!(c.unchanged_lines(5), vec!["aaa, ", "bbb, ", "ccc"]);
        assert_eq!(c.unchanged_lines(100), vec!["aaa, bbb, ccc"]);
    }
}
