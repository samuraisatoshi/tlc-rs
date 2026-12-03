//! O módulo `TransitiveClosure`: o fecho transitivo de uma relação pelo algoritmo de Warshall.
//!
//! Derivado de `tlc2/module/TransitiveClosure.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

// O algoritmo de Warshall porta os laços por índice do original.
#![allow(clippy::needless_range_loop)]

use tla_msg::ec;
use tla_value::error::VResult;
use tla_value::Value;

use super::sequences::elements;
use super::support::{eval_error, fp64, ppr};

/// `Warshall(rel)`.
pub fn warshall(args: &[Value]) -> VResult<Value> {
    let rel = &args[0];
    if !rel.is_enumerable() {
        return Err(eval_error(
            ec::TLC_MODULE_APPLYING_TO_WRONG_VALUE,
            &["TransitiveClosure", "an enumerable set", &ppr(rel)?],
        ));
    }
    let max_len = (2 * rel.size()?).max(0) as usize;
    let mut matrix = vec![vec![false; max_len]; max_len];
    let mut enumeration = rel.elements()?.expect("um conjunto enumerável");
    let mut elem_list: Vec<Value> = Vec::new();
    // `Hashtable<Value, Integer>`: o `equals` só roda entre chaves de mesma impressão digital.
    let mut numbers: Vec<(i32, Value, usize)> = Vec::new();
    let fp = fp64();
    let mut cnt = 0usize;
    while let Some(elem) = enumeration.next_element()? {
        let pair = match elements(&elem)? {
            Some(pair) if pair.len() == 2 => pair,
            _ => {
                return Err(eval_error(
                    ec::TLC_MODULE_TRANSITIVE_CLOSURE,
                    &[&ppr(&elem)?],
                ))
            }
        };
        let mut positions = [0usize; 2];
        for (slot, member) in pair.iter().enumerate() {
            let hash = member.hash_code(&fp)?;
            let mut known = None;
            for (entry_hash, entry, number) in &numbers {
                if *entry_hash == hash && member.equals(entry)? {
                    known = Some(*number);
                    break;
                }
            }
            positions[slot] = match known {
                Some(number) => number,
                None => {
                    numbers.push((hash, member.clone(), cnt));
                    elem_list.push(member.clone());
                    cnt += 1;
                    cnt - 1
                }
            };
        }
        matrix[positions[0]][positions[1]] = true;
    }
    for y in 0..cnt {
        for x in 0..cnt {
            if matrix[x][y] {
                for z in 0..cnt {
                    if matrix[y][z] {
                        matrix[x][z] = true;
                    }
                }
            }
        }
    }
    let mut result = Vec::new();
    for i in 0..cnt {
        for j in 0..cnt {
            if matrix[i][j] {
                result.push(Value::tuple(vec![
                    elem_list[i].clone(),
                    elem_list[j].clone(),
                ]));
            }
        }
    }
    Ok(Value::set(result, false))
}
