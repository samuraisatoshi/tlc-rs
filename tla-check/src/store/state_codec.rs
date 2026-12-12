// obsidian-vault/01-Architecture/FRONTIER-STORE.md
use std::sync::{Arc, Mutex};

use tla_eval::state::StateMut;
use tla_value::set_enum::SetEnum;
use tla_value::Value;

use super::schema_cache::{take_slab_buf, with_record_scratch, SchemaBook};
use super::wire::{
    put_u64, put_var_u32, put_var_u64, put_zigzag_i32, WireReader, FCN_SCHEMA_INLINE_BASE,
    FCN_SCHEMA_INLINE_MAX, INT_INLINE_BASE, INT_INLINE_MAX, INT_INLINE_MIN, MODEL_INLINE_BASE,
    MODEL_INLINE_MAX, RCD_SCHEMA_INLINE_BASE, RCD_SCHEMA_INLINE_MAX, SET_NORM_INLINE_BASE,
    SET_NORM_INLINE_MAX, TAG_FALSE, TAG_FCN_DOM, TAG_FCN_INTV, TAG_FCN_SCHEMA, TAG_INT,
    TAG_INTERVAL, TAG_MODEL, TAG_MODEL_ID, TAG_NONE, TAG_NULL, TAG_RECORD, TAG_RECORD_SCHEMA,
    TAG_SET, TAG_SET_NORM, TAG_SIDE, TAG_STR, TAG_TRUE, TAG_TUPLE, TAG_UNDEF, TUPLE_INLINE_BASE,
    TUPLE_INLINE_MAX,
};

#[derive(Debug, Default)]
pub struct SideTable {
    inner: Mutex<(Vec<Option<Value>>, Vec<u32>)>,
    schemas: SchemaBook,
}

impl SideTable {
    pub fn new() -> Arc<SideTable> {
        Arc::new(SideTable::default())
    }

    #[inline]
    pub(super) fn schemas(&self) -> &SchemaBook {
        &self.schemas
    }

    pub fn insert(&self, value: Value) -> u32 {
        let copy = value.unshared_copy();
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(free_idx) = guard.1.pop() {
            guard.0[free_idx as usize] = Some(copy);
            free_idx
        } else {
            let idx = guard.0.len();
            assert!(idx < u32::MAX as usize, "side table overflow");
            guard.0.push(Some(copy));
            idx as u32
        }
    }

    pub fn take(&self, id: u32) -> Value {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let val = guard
            .0
            .get_mut(id as usize)
            .and_then(Option::take)
            .unwrap_or(Value::Null);
        guard.1.push(id);
        val
    }
}

pub fn encode_raw_batch_buf(
    items: &[(usize, u64, u32, Arc<StateMut>)],
    side: &SideTable,
) -> Vec<u8> {
    debug_assert!(items.is_empty() || items.iter().all(|it| it.2 == items[0].2));
    let mut buf = take_slab_buf(items.len().saturating_mul(64).max(4096));
    for (loc, fp, _lvl, state) in items {
        encode_state_record(&mut buf, *loc, *fp, state, side);
    }
    buf
}

pub fn encode_state_record(
    buf: &mut Vec<u8>,
    loc: usize,
    fingerprint: u64,
    state: &StateMut,
    side: &SideTable,
) {
    with_record_scratch(|scratch| {
        put_var_u64(scratch, loc as u64);
        put_u64(scratch, fingerprint);
        state.with_values(|slots| {
            assert!(slots.len() <= u32::MAX as usize, "var count overflow");
            put_var_u32(scratch, slots.len() as u32);
            for slot in slots {
                match slot {
                    None => scratch.push(TAG_NONE),
                    Some(v) => encode_value(scratch, v, side),
                }
            }
        });
        assert!(scratch.len() <= u32::MAX as usize, "record size overflow");
        put_var_u32(buf, scratch.len() as u32);
        buf.extend_from_slice(scratch);
    });
}

fn encode_value(buf: &mut Vec<u8>, value: &Value, side: &SideTable) {
    match value {
        Value::Bool(false) => buf.push(TAG_FALSE),
        Value::Bool(true) => buf.push(TAG_TRUE),
        Value::Int(v) => {
            if *v >= INT_INLINE_MIN && *v <= INT_INLINE_MAX {
                buf.push(INT_INLINE_BASE + (*v - INT_INLINE_MIN) as u8);
            } else {
                buf.push(TAG_INT);
                put_zigzag_i32(buf, *v);
            }
        }
        Value::Str(tok) => {
            buf.push(TAG_STR);
            put_var_u32(buf, tok.get());
        }
        Value::Model(m) => {
            if let Some(id) = side.schemas.intern_model(m) {
                if id <= MODEL_INLINE_MAX {
                    buf.push(MODEL_INLINE_BASE + id as u8);
                } else {
                    buf.push(TAG_MODEL_ID);
                    put_var_u32(buf, id);
                }
            } else {
                buf.push(TAG_MODEL);
                put_var_u32(buf, m.val.get());
                put_var_u32(buf, u32::from(m.index));
                put_var_u32(buf, u32::from(m.ty));
            }
        }
        Value::Undef => buf.push(TAG_UNDEF),
        Value::Null => buf.push(TAG_NULL),
        Value::Interval(intv) => {
            buf.push(TAG_INTERVAL);
            put_zigzag_i32(buf, intv.low);
            put_zigzag_i32(buf, intv.high);
        }
        Value::Set(set) => encode_set_enum(buf, set, side),
        Value::Tuple(tuple) => {
            let len = tuple.elems.len();
            if len <= TUPLE_INLINE_MAX {
                buf.push(TUPLE_INLINE_BASE + len as u8);
            } else {
                buf.push(TAG_TUPLE);
                put_var_u32(buf, len as u32);
            }
            for elem in &tuple.elems {
                encode_value(buf, elem, side);
            }
        }
        Value::Record(rcd) => {
            let is_norm = rcd.is_normalized();
            rcd.with_raw_parts(|names, values| {
                if is_norm {
                    if let Some(schema_id) = side.schemas.intern_rcd(rcd.shared_names_arc(), names)
                    {
                        if schema_id <= RCD_SCHEMA_INLINE_MAX {
                            buf.push(RCD_SCHEMA_INLINE_BASE + schema_id as u8);
                        } else {
                            buf.push(TAG_RECORD_SCHEMA);
                            put_var_u32(buf, schema_id);
                        }
                        for val in values {
                            encode_value(buf, val, side);
                        }
                        return;
                    }
                }
                buf.push(TAG_RECORD);
                buf.push(u8::from(is_norm));
                put_var_u32(buf, names.len() as u32);
                for &tok in names {
                    put_var_u32(buf, tok.get());
                }
                for val in values {
                    encode_value(buf, val, side);
                }
            });
        }
        Value::Fcn(fcn) => {
            if let Some(intv) = fcn.intv {
                buf.push(TAG_FCN_INTV);
                put_zigzag_i32(buf, intv.low);
                put_zigzag_i32(buf, intv.high);
                fcn.with_raw_parts(|_, values| {
                    put_var_u32(buf, values.len() as u32);
                    for val in values {
                        encode_value(buf, val, side);
                    }
                });
            } else {
                let is_norm = fcn.is_normalized();
                fcn.with_raw_parts(|domain, values| {
                    let dom = domain.unwrap_or(&[]);
                    if is_norm {
                        if let Some(dom_arc) = fcn.shared_domain_arc() {
                            if let Some(schema_id) = side.schemas.intern_fcn(dom_arc, dom) {
                                if schema_id <= FCN_SCHEMA_INLINE_MAX {
                                    buf.push(FCN_SCHEMA_INLINE_BASE + schema_id as u8);
                                } else {
                                    buf.push(TAG_FCN_SCHEMA);
                                    put_var_u32(buf, schema_id);
                                }
                                for v in values {
                                    encode_value(buf, v, side);
                                }
                                return;
                            }
                        }
                    }
                    buf.push(TAG_FCN_DOM);
                    buf.push(u8::from(is_norm));
                    put_var_u32(buf, dom.len() as u32);
                    for d in dom {
                        encode_value(buf, d, side);
                    }
                    for v in values {
                        encode_value(buf, v, side);
                    }
                });
            }
        }
        other => {
            if tla_value::lazy::is_expand_enabled() {
                if let Value::Ext(ext) = other {
                    if let Some(fcn_val) = ext.cached_fcn_rcd() {
                        encode_value(buf, &fcn_val, side);
                        return;
                    }
                }
                if let Some(set) = other.cached_set_enum() {
                    encode_set_enum(buf, &set, side);
                    return;
                }
            }
            buf.push(TAG_SIDE);
            let id = side.insert(other.clone());
            put_var_u32(buf, id);
        }
    }
}

#[inline]
fn encode_set_enum(buf: &mut Vec<u8>, set: &SetEnum, side: &SideTable) {
    let is_norm = set.is_normalized();
    set.with_raw_elems(|elems| {
        if is_norm {
            if elems.len() <= SET_NORM_INLINE_MAX {
                buf.push(SET_NORM_INLINE_BASE + elems.len() as u8);
            } else {
                buf.push(TAG_SET_NORM);
                put_var_u32(buf, elems.len() as u32);
            }
        } else {
            buf.push(TAG_SET);
            buf.push(0);
            put_var_u32(buf, elems.len() as u32);
        }
        for elem in elems {
            encode_value(buf, elem, side);
        }
    });
}

pub fn scan_slab_locs(bytes: &[u8], out: &mut Vec<usize>) {
    let mut reader = WireReader::new(bytes);
    while !reader.is_empty() {
        let payload_len = reader.read_var_u32() as usize;
        let next_pos = reader.pos() + payload_len;
        let loc = reader.read_var_u64() as usize;
        out.push(loc);
        reader.set_pos(next_pos);
    }
}
