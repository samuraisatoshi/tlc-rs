//! O formatador de colunas: recebe a árvore de um valor e o devolve quebrado em linhas que cabem na largura pedida.
//!
//! Derivado de `tlc2/pprint/Format.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use super::parse::{Tree, CONSTANT, FUNCTION, RECORD, SEQUENCE, SET, SUBSET};
use super::Fail;

/// Como cada tipo de valor se abre, se fecha e se separa: `pad` é o preenchimento das linhas
/// seguintes, `sep` o que segue cada componente, `div` o que separa o par e `div_pad` o
/// preenchimento extra da linha do segundo elemento de um par.
struct Style {
    open: &'static str,
    close: &'static str,
    pad: &'static str,
    sep: &'static str,
    div: &'static str,
    div_pad: &'static str,
}

const SET_STYLE: Style = Style {
    open: "{ ",
    close: " }",
    pad: "  ",
    sep: ",",
    div: "",
    div_pad: "",
};
const SEQ_STYLE: Style = Style {
    open: "<< ",
    close: " >>",
    pad: "   ",
    sep: ",",
    div: "",
    div_pad: "",
};
const FUN_STYLE: Style = Style {
    open: "( ",
    close: " )",
    pad: "  ",
    sep: " @@",
    div: " :>",
    div_pad: "    ",
};
const REC_STYLE: Style = Style {
    open: "[ ",
    close: " ]",
    pad: "  ",
    sep: ",",
    div: " |->",
    div_pad: "    ",
};
const SUBSET_STYLE: Style = Style {
    open: "SUBSET ",
    close: " ",
    pad: " ",
    sep: ",",
    div: "",
    div_pad: "",
};

/// `Format.format(value, columnwidth, trailerwidth, leftpad)`: o valor no formato original se
/// cabe na linha; senão quebrado em várias, conforme o tipo.
pub(super) fn format(
    tree: &Tree,
    value: usize,
    column_width: i32,
    trailer_width: i32,
    left_pad: &str,
) -> Result<String, Fail> {
    if tree.length(value) <= column_width - trailer_width {
        return Ok(tree.value(value));
    }
    match tree.ty(value) {
        CONSTANT => Ok(tree.value(value)),
        SET => simple(
            tree,
            value,
            column_width,
            trailer_width,
            left_pad,
            &SET_STYLE,
        ),
        SEQUENCE => simple(
            tree,
            value,
            column_width,
            trailer_width,
            left_pad,
            &SEQ_STYLE,
        ),
        FUNCTION => pairs(
            tree,
            value,
            column_width,
            trailer_width,
            left_pad,
            &FUN_STYLE,
        ),
        RECORD => pairs(
            tree,
            value,
            column_width,
            trailer_width,
            left_pad,
            &REC_STYLE,
        ),
        SUBSET => simple(
            tree,
            value,
            column_width,
            trailer_width,
            left_pad,
            &SUBSET_STYLE,
        ),
        _ => Err(Fail),
    }
}

fn simple(
    tree: &Tree,
    list: usize,
    column_width: i32,
    trailer_width: i32,
    left_pad: &str,
    style: &Style,
) -> Result<String, Fail> {
    let inner = values(
        tree,
        tree.children(list),
        column_width - style.open.len().max(style.pad.len()) as i32,
        trailer_width + style.close.len() as i32,
        &format!("{left_pad}{}", style.pad),
        style.sep,
    )?;
    Ok(format!("{}{inner}{}", style.open, style.close))
}

fn values(
    tree: &Tree,
    first: Option<usize>,
    column_width: i32,
    trailer_width: i32,
    left_pad: &str,
    sep: &str,
) -> Result<String, Fail> {
    let mut out = String::new();
    let mut current = first;
    while let Some(value) = current {
        if tree.next(value).is_some() {
            // não é o último: deixa lugar para o separador
            out.push_str(&format(
                tree,
                value,
                column_width,
                sep.len() as i32,
                left_pad,
            )?);
            out.push_str(sep);
            out.push('\n');
            out.push_str(left_pad);
        } else {
            out.push_str(&format(tree, value, column_width, trailer_width, left_pad)?);
        }
        current = tree.next(value);
    }
    Ok(out)
}

fn pairs(
    tree: &Tree,
    list: usize,
    column_width: i32,
    trailer_width: i32,
    left_pad: &str,
    style: &Style,
) -> Result<String, Fail> {
    let inner = pair_list(
        tree,
        tree.children(list),
        column_width - style.open.len().max(style.pad.len()) as i32,
        trailer_width + style.close.len() as i32,
        &format!("{left_pad}{}", style.pad),
        style,
    )?;
    Ok(format!("{}{inner}{}", style.open, style.close))
}

fn pair_list(
    tree: &Tree,
    first: Option<usize>,
    column_width: i32,
    trailer_width: i32,
    left_pad: &str,
    style: &Style,
) -> Result<String, Fail> {
    let (sep, div, div_pad) = (style.sep, style.div, style.div_pad);
    let sep_len = sep.len() as i32;
    let div_len = div.len() as i32;
    let mut out = String::new();
    let mut current = first;
    while let Some(pair) = current {
        let arg = tree.children(pair).ok_or(Fail)?;
        let val = tree.next(arg).ok_or(Fail)?;
        let deeper = format!("{left_pad}{div_pad}");
        let value_width = column_width - div_pad.len() as i32;
        if tree.next(pair).is_some() {
            // um par que não é o último: o separador entra no fim do valor
            if tree.length(arg) + div_len + 1 + tree.length(val) + sep_len <= column_width {
                out.push_str(&format!(
                    "{}{div} {}{sep}\n{left_pad}",
                    tree.value(arg),
                    tree.value(val)
                ));
            } else if tree.length(arg) + div_len <= column_width {
                out.push_str(&format!(
                    "{}{div}\n{left_pad}{div_pad}{}{sep}\n{left_pad}",
                    tree.value(arg),
                    format(tree, val, value_width, sep_len, &deeper)?
                ));
            } else {
                out.push_str(&format!(
                    "{}{div}\n{left_pad}{div_pad}{}{sep}\n{left_pad}",
                    format(tree, arg, column_width, trailer_width + div_len, left_pad)?,
                    format(tree, val, value_width, sep_len, &deeper)?
                ));
            }
        } else if tree.length(arg) + div_len + 1 + tree.length(val) <= column_width - trailer_width
        {
            // o último par: deixa o espaço do fim da linha, sem separador
            out.push_str(&format!("{}{div} {}", tree.value(arg), tree.value(val)));
        } else if tree.length(arg) + div_len <= column_width {
            out.push_str(&format!(
                "{}{div}\n{left_pad}{div_pad}{}",
                tree.value(arg),
                format(tree, val, value_width, trailer_width, &deeper)?
            ));
        } else {
            out.push_str(&format!(
                "{}{div}\n{left_pad}{div_pad}{}",
                format(tree, arg, column_width, trailer_width + div_len, left_pad)?,
                format(tree, val, value_width, trailer_width, &deeper)?
            ));
        }
        current = tree.next(pair);
    }
    Ok(out)
}
