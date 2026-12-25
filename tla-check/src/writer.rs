//! Os arquivos de estado de `-dump`: o `StateWriter` (texto) e o `DotStateWriter` (grafo), com o
//! mesmo cabeçalho, as mesmas linhas e a mesma ordem de escrita do jar.
//!
//! Derivado de `tlc2/util/StateWriter.java` e `tlc2/util/DotStateWriter.java` do TLA+ Tools, tag
//! v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use std::collections::BTreeMap;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Write};

use crate::run::DumpOptions;

/// O escritor de estados: um arquivo só, em texto ou em dot.
pub struct StateWriter {
    out: BufWriter<File>,
    /// O nome do arquivo, para a cópia de `snapshot`.
    file: String,
    dot: bool,
    colorize: bool,
    action_labels: bool,
    snapshot: bool,
    /// O número do estado no formato de texto.
    state_num: u64,
    /// A cor de cada ação, na ordem em que as ações aparecem (`colorGen` começa em 1).
    action_colors: HashMap<String, i32>,
    color_gen: i32,
    /// Os nós de cada nível, para as linhas `{rank = same; ...}`.
    ranks: BTreeMap<i32, Vec<i64>>,
}

impl StateWriter {
    /// Abre o arquivo e, no dot, escreve o cabeçalho (o jar falha cedo se o nome não abre).
    pub fn open(options: &DumpOptions) -> Result<StateWriter, String> {
        let file = File::create(&options.file).map_err(|_| {
            format!(
                "Error: Given file name {} for dumping states invalid.",
                options.file
            )
        })?;
        let mut writer = StateWriter {
            out: BufWriter::new(file),
            file: options.file.clone(),
            dot: options.dot,
            colorize: options.colorize,
            action_labels: options.action_labels,
            snapshot: options.snapshot,
            state_num: 1,
            action_colors: HashMap::new(),
            color_gen: 1,
            ranks: BTreeMap::new(),
        };
        if options.dot {
            let _ = writer.out.write_all(b"strict digraph DiskGraph {\n");
            let _ = writer.out.write_all(b"node [shape=box,style=rounded]\n");
            if options.colorize {
                let _ = writer.out.write_all(b"edge [colorscheme=\"paired12\"]\n");
            }
            let _ = writer.out.write_all(b"nodesep=0.35;\n");
            let _ = writer.out.write_all(b"subgraph cluster_graph {\n");
            let _ = writer.out.write_all(b"color=\"white\";\n");
            let _ = writer.out.flush();
        }
        Ok(writer)
    }

    /// `writeState(state)`: o estado inicial, com o estilo preenchido no dot.
    pub fn initial(&mut self, fingerprint: u64, text: &str, level: i32) {
        let fp = fingerprint as i64;
        if self.dot {
            let _ = writeln!(self.out, "{fp} [label=\"{}\",style = filled]", escape(text));
            self.rank(level, fp);
            self.snapshot();
        } else {
            let _ = writeln!(self.out, "State {}:\n{text}", self.state_num);
            self.state_num += 1;
        }
    }

    /// `writeState(state, successor, new, action)`: a aresta e, se o sucessor é novo, o rótulo.
    pub fn successor(
        &mut self,
        current: u64,
        successor: u64,
        text: &str,
        new: bool,
        level: i32,
        action: Option<&str>,
    ) {
        if self.dot {
            let current = current as i64;
            let successor_fp = successor as i64;
            let _ = write!(self.out, "{current} -> {successor_fp}");
            if let Some(action) = action {
                let color = if self.colorize {
                    self.action_color(action).to_string()
                } else {
                    "black".to_string()
                };
                let label = if self.action_labels { action } else { "" };
                let _ = write!(
                    self.out,
                    " [label=\"{label}\",color=\"{color}\",fontcolor=\"{color}\"]"
                );
            }
            let _ = writeln!(self.out, ";");
            if new {
                let _ = writeln!(self.out, "{successor_fp} [label=\"{}\"];", escape(text));
            }
            self.rank(level, current);
            self.snapshot();
        } else if new {
            let _ = writeln!(self.out, "State {}:\n{text}", self.state_num);
            self.state_num += 1;
        }
    }

    /// `close()`: as linhas de rank, a legenda e o fecho do grafo.
    pub fn close(&mut self) {
        if self.dot {
            let ranks = std::mem::take(&mut self.ranks);
            for nodes in ranks.values() {
                let _ = write!(self.out, "{{rank = same; ");
                for node in java_set_order(nodes) {
                    let _ = write!(self.out, "{node};");
                }
                let _ = writeln!(self.out, "}}");
            }
            let _ = writeln!(self.out, "}}");
            if self.colorize && self.action_colors.len() > 1 {
                let legend = self.legend();
                let _ = self.out.write_all(legend.as_bytes());
            }
            let _ = write!(self.out, "}}");
        }
        let _ = self.out.flush();
    }

    fn rank(&mut self, level: i32, fingerprint: i64) {
        let nodes = self.ranks.entry(level).or_default();
        if !nodes.contains(&fingerprint) {
            nodes.push(fingerprint);
        }
    }

    fn action_color(&mut self, action: &str) -> i32 {
        if let Some(color) = self.action_colors.get(action) {
            return *color;
        }
        self.color_gen += 1;
        self.action_colors
            .insert(action.to_string(), self.color_gen);
        self.color_gen
    }

    /// `dotLegend`: a legenda das cores quando há mais de uma ação.
    fn legend(&self) -> String {
        let mut text = String::from("subgraph cluster_legend {");
        text.push_str("graph[style=bold];");
        text.push_str("label = \"Next State Actions\" style=\"solid\"\n");
        text.push_str(
            "node [ labeljust=\"l\",colorscheme=\"paired12\",style=filled,shape=record ]\n",
        );
        for (action, color) in &self.action_colors {
            text.push_str(&format!(
                "{} [label=\"{}\",fillcolor={}]\n",
                action.replace('!', ":"),
                action,
                color
            ));
        }
        text.push('}');
        text
    }

    /// `snapshot()`: copia o arquivo para `<nome>_snapshot.dot` e o fecha com os ranks.
    fn snapshot(&mut self) {
        if !self.snapshot {
            return;
        }
        let _ = self.out.flush();
        let Ok(text) = std::fs::read(&self.file) else {
            return;
        };
        let snapshot = self.file.replace(".dot", "_snapshot.dot");
        if let Ok(mut file) = File::create(&snapshot) {
            let _ = file.write_all(&text);
            let mut tail = String::new();
            for nodes in self.ranks.values() {
                tail.push_str("{rank = same; ");
                for node in nodes {
                    tail.push_str(&format!("{node};"));
                }
                tail.push_str("}\n");
            }
            tail.push_str("}\n");
            if self.colorize && self.action_colors.len() > 1 {
                tail.push_str(&self.legend());
            }
            tail.push('}');
            let _ = file.write_all(tail.as_bytes());
        }
    }
}

/// A ordem em que o `HashSet<Long>` do jar entrega os nós de um rank (`rankToNodes`), que é a
/// ordem em que eles saem no arquivo. É a ordem dos baldes do `HashMap`: o índice é
/// `spread(Long.hashCode()) & (capacidade-1)`, os baldes vão do 0 ao último e, dentro do balde, os
/// elementos ficam na ordem de inserção (aqui, a da lista de ranks). A capacidade começa em 16 e
/// dobra quando o tamanho passa de 3/4 dela, e o `rehash` conserva a ordem relativa de cada balde.
///
/// Medido: com três estados de nível 1 o jar escreve os três no mesmo rank, na ordem dos baldes
/// (`-686…`, `-711…`, `-340…`), que não é a de inserção.
fn java_set_order(nodes: &[i64]) -> Vec<i64> {
    let mut capacity = 16usize;
    while nodes.len() > capacity / 4 * 3 {
        capacity *= 2;
    }
    let mut ordered: Vec<(usize, i64)> = nodes
        .iter()
        .map(|&node| (java_bucket(node, capacity), node))
        .collect();
    // A ordenação é estável: dois nós no mesmo balde ficam na ordem de inserção, como no jar.
    ordered.sort_by_key(|(bucket, _)| *bucket);
    ordered.into_iter().map(|(_, node)| node).collect()
}

/// O índice do balde de um `long` no `HashMap` do Java, na capacidade dada.
fn java_bucket(value: i64, capacity: usize) -> usize {
    let bits = value as u64;
    let hash = (bits ^ (bits >> 32)) as u32;
    let spread = hash ^ (hash >> 16);
    (spread as usize) & (capacity - 1)
}
/// `states2dot`: o texto do estado escapado e sem as quebras de linha externas.
fn escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .trim()
        .replace('\n', "\\n")
}
