//! O relatório de `-coverage`: o cabeçalho de cada raiz e a árvore impressa com o colapso do
//! `OpApplNodeWrapper.print` (a indentação `|` é o nível e o nó colapsa quando todas as
//! contagens do subárvore são iguais à dele).
//!
//! Derivado de `tlc2/tool/coverage/ActionWrapper.java` e `OpApplNodeWrapper.java` do TLA+ Tools,
//! tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use std::collections::BTreeSet;

use tla_msg::{clock, sink};

use super::{enabled, Relation, Root, TABLE};

/// `CostModelCreator.report`: a tabela no fim da execução.
pub(super) fn emit() {
    if !enabled() {
        return;
    }
    TABLE.with(|cell| {
        let mut cell = cell.borrow_mut();
        let Some(table) = cell.as_mut() else {
            return;
        };
        sink::println(&format!("The coverage statistics at {}", clock::now()));
        for root in &mut table.roots {
            let location = root.spec.label.clone();
            match root.spec.relation {
                Relation::Init => sink::println(&format!(
                    "{location}: {}:{}",
                    root.nodes[0].eval,
                    root.nodes[0].eval + root.nodes[0].secondary
                )),
                Relation::Next => sink::println(&format!(
                    "{location}: {}:{}",
                    root.nodes[0].secondary, root.nodes[0].eval
                )),
                Relation::Prop => sink::println(&location),
            }
            let children = root.nodes[0].children.clone();
            for child in children {
                print(root, child, 0, true);
            }
        }
        sink::println("End of statistics.");
    });
}

/// `OpApplNodeWrapper.print`.
fn print(root: &mut Root, index: usize, level: usize, fresh: bool) {
    let mut collected: BTreeSet<u64> = BTreeSet::new();
    let children: Vec<usize> = root.nodes[index].children.clone();
    for child in children {
        collect(root, child, &mut collected, fresh);
    }
    let eval = eval_count(root, index, fresh);
    let primed = root.nodes[index].primed;
    if collected.is_empty() {
        if eval == 0 && !primed {
            return;
        }
        print_self(root, index, level);
        return;
    }
    if collected.len() == 1 {
        let count = *collected.iter().next().unwrap_or(&0);
        if count < eval {
            print_self(root, index, level);
            print_children(root, index, level + 1);
            return;
        }
        if !primed && eval == 0 && count != 0 {
            print_self_count(root, index, level, count);
            return;
        }
        if eval == count && count == 0 {
            if primed {
                print_self(root, index, level);
            }
            print_children(root, index, level + 1);
            return;
        }
        if eval == count {
            print_self(root, index, level);
            return;
        }
    }
    if eval > 0 || primed {
        print_self(root, index, level);
    }
    print_children(root, index, level + 1);
}

fn print_children(root: &mut Root, index: usize, level: usize) {
    let children: Vec<usize> = root.nodes[index].children.clone();
    for child in children {
        print(root, child, level, false);
    }
}

fn eval_count(root: &Root, index: usize, fresh: bool) -> u64 {
    if fresh {
        root.nodes[index].eval
    } else {
        root.nodes[index].snapshot
    }
}

/// `printSelf(level)`: a contagem (e o `secondary`, quando há) com a indentação `|` do nível.
fn print_self(root: &Root, index: usize, level: usize) {
    print_self_count(root, index, level, eval_count(root, index, true));
}

fn print_self_count(root: &Root, index: usize, level: usize, count: u64) {
    let indent = "|".repeat(level);
    sink::println(&format!(
        "  {indent}{}: {count}",
        root.nodes[index].location
    ));
}

/// `collectAndFreezeEvalCounts`: congela o `snapshot` na primeira travessia (`FRESH`).
fn collect(root: &mut Root, index: usize, result: &mut BTreeSet<u64>, fresh: bool) {
    if fresh {
        let snapshot = root.nodes[index].eval;
        root.nodes[index].snapshot = snapshot;
        let mut counts: BTreeSet<u64> = BTreeSet::new();
        if snapshot > 0 || root.nodes[index].primed {
            counts.insert(snapshot);
        }
        let children: Vec<usize> = root.nodes[index].children.clone();
        for child in children {
            collect(root, child, &mut counts, true);
        }
        root.nodes[index].child_counts = counts;
    }
    for count in &root.nodes[index].child_counts {
        result.insert(*count);
    }
}
