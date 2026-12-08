use std::sync::{Arc, Mutex};

use tla_eval::state::StateMut;
use tla_intern::Tok;
use tla_value::fcn_rcd::FcnRcd;
use tla_value::interval::Interval;
use tla_value::model::ModelValue;
use tla_value::record::Record;
use tla_value::set_enum::SetEnum;
use tla_value::tuple::Tuple;
use tla_value::Value;

use super::schema_cache::{fallback_dom_schema, fallback_rcd_schema, take_slab_buf, SchemaBook};

const TAG_NONE: u8 = 0;
const TAG_FALSE: u8 = 1;
const TAG_TRUE: u8 = 2;
const TAG_INT: u8 = 3;
const TAG_STR: u8 = 4;
const TAG_MODEL: u8 = 5;
const TAG_UNDEF: u8 = 6;
const TAG_NULL: u8 = 7;
const TAG_INTERVAL: u8 = 8;
const TAG_SET: u8 = 9;
const TAG_TUPLE: u8 = 10;
const TAG_RECORD: u8 = 11;
const TAG_FCN_INTV: u8 = 12;
const TAG_FCN_DOM: u8 = 13;
const TAG_SIDE: u8 = 14;
const TAG_RECORD_SCHEMA: u8 = 15;
const TAG_FCN_SCHEMA: u8 = 16;

#[derive(Debug, Default)]
pub struct SideTable {
    inner: Mutex<(Vec<Option<Value>>, Vec<u32>)>,
    schemas: SchemaBook,
}

impl SideTable {
    pub fn new() -> Arc<SideTable> {
        Arc::new(SideTable::default())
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

#[inline]
fn put_u16(buf: &mut Vec<u8>, v: u16) {
    buf.extend_from_slice(&v.to_le_bytes());
}

#[inline]
fn put_u32(buf: &mut Vec<u8>, v: u32) {
    buf.extend_from_slice(&v.to_le_bytes());
}

#[inline]
fn put_i32(buf: &mut Vec<u8>, v: i32) {
    buf.extend_from_slice(&v.to_le_bytes());
}

#[inline]
fn put_u64(buf: &mut Vec<u8>, v: u64) {
    buf.extend_from_slice(&v.to_le_bytes());
}

pub fn encode_raw_batch_buf(
    items: &[(usize, u64, u32, Arc<StateMut>)],
    side: &SideTable,
) -> Vec<u8> {
    let mut buf = take_slab_buf(items.len().saturating_mul(96).max(4096));
    for (loc, fp, lvl, state) in items {
        encode_state_record(&mut buf, *loc, *fp, *lvl, state, side);
    }
    buf
}

pub fn encode_state_record(
    buf: &mut Vec<u8>,
    loc: usize,
    fingerprint: u64,
    level: u32,
    state: &StateMut,
    side: &SideTable,
) {
    let len_pos = buf.len();
    put_u32(buf, 0);
    let payload_start = buf.len();
    put_u64(buf, loc as u64);
    put_u64(buf, fingerprint);
    put_u32(buf, level);
    state.with_values(|slots| {
        assert!(slots.len() <= u16::MAX as usize, "var count overflow");
        put_u16(buf, slots.len() as u16);
        for slot in slots {
            match slot {
                None => buf.push(TAG_NONE),
                Some(v) => encode_value(buf, v, side),
            }
        }
    });
    let payload_len = (buf.len() - payload_start) as u32;
    buf[len_pos..len_pos + 4].copy_from_slice(&payload_len.to_le_bytes());
}

fn encode_value(buf: &mut Vec<u8>, value: &Value, side: &SideTable) {
    match value {
        Value::Bool(false) => buf.push(TAG_FALSE),
        Value::Bool(true) => buf.push(TAG_TRUE),
        Value::Int(v) => {
            buf.push(TAG_INT);
            put_i32(buf, *v);
        }
        Value::Str(tok) => {
            buf.push(TAG_STR);
            put_u32(buf, tok.get());
        }
        Value::Model(m) => {
            buf.push(TAG_MODEL);
            put_u32(buf, m.val.get());
            put_u16(buf, m.index);
            put_u16(buf, m.ty);
        }
        Value::Undef => buf.push(TAG_UNDEF),
        Value::Null => buf.push(TAG_NULL),
        Value::Interval(intv) => {
            buf.push(TAG_INTERVAL);
            put_i32(buf, intv.low);
            put_i32(buf, intv.high);
        }
        Value::Set(set) => encode_set_enum(buf, set, side),
        Value::Tuple(tuple) => {
            buf.push(TAG_TUPLE);
            put_u32(buf, tuple.elems.len() as u32);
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
                        buf.push(TAG_RECORD_SCHEMA);
                        put_u32(buf, schema_id);
                        for val in values {
                            encode_value(buf, val, side);
                        }
                        return;
                    }
                }
                buf.push(TAG_RECORD);
                buf.push(u8::from(is_norm));
                put_u32(buf, names.len() as u32);
                for &tok in names {
                    put_u32(buf, tok.get());
                }
                for val in values {
                    encode_value(buf, val, side);
                }
            });
        }
        Value::Fcn(fcn) => {
            if let Some(intv) = fcn.intv {
                buf.push(TAG_FCN_INTV);
                put_i32(buf, intv.low);
                put_i32(buf, intv.high);
                fcn.with_raw_parts(|_, values| {
                    put_u32(buf, values.len() as u32);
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
                                buf.push(TAG_FCN_SCHEMA);
                                put_u32(buf, schema_id);
                                for v in values {
                                    encode_value(buf, v, side);
                                }
                                return;
                            }
                        }
                    }
                    buf.push(TAG_FCN_DOM);
                    buf.push(u8::from(is_norm));
                    put_u32(buf, dom.len() as u32);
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
            put_u32(buf, id);
        }
    }
}

#[inline]
fn encode_set_enum(buf: &mut Vec<u8>, set: &SetEnum, side: &SideTable) {
    buf.push(TAG_SET);
    buf.push(u8::from(set.is_normalized()));
    set.with_raw_elems(|elems| {
        put_u32(buf, elems.len() as u32);
        for elem in elems {
            encode_value(buf, elem, side);
        }
    });
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    #[inline]
    fn read_u8(&mut self) -> u8 {
        let b = self.bytes[self.pos];
        self.pos += 1;
        b
    }

    #[inline]
    fn read_u16(&mut self) -> u16 {
        let mut arr = [0u8; 2];
        arr.copy_from_slice(&self.bytes[self.pos..self.pos + 2]);
        self.pos += 2;
        u16::from_le_bytes(arr)
    }

    #[inline]
    fn read_u32(&mut self) -> u32 {
        let mut arr = [0u8; 4];
        arr.copy_from_slice(&self.bytes[self.pos..self.pos + 4]);
        self.pos += 4;
        u32::from_le_bytes(arr)
    }

    #[inline]
    fn read_i32(&mut self) -> i32 {
        let mut arr = [0u8; 4];
        arr.copy_from_slice(&self.bytes[self.pos..self.pos + 4]);
        self.pos += 4;
        i32::from_le_bytes(arr)
    }

    #[inline]
    fn read_u64(&mut self) -> u64 {
        let mut arr = [0u8; 8];
        arr.copy_from_slice(&self.bytes[self.pos..self.pos + 8]);
        self.pos += 8;
        u64::from_le_bytes(arr)
    }
}

pub fn decode_slab_records(
    bytes: &[u8],
    expected_count: usize,
    side: &SideTable,
) -> Vec<(usize, u64, u32, Arc<StateMut>)> {
    let mut reader = Reader { bytes, pos: 0 };
    let mut out = Vec::with_capacity(expected_count);
    while reader.pos < bytes.len() {
        let _payload_len = reader.read_u32();
        let loc = reader.read_u64() as usize;
        let fingerprint = reader.read_u64();
        let level = reader.read_u32();
        let num_vars = reader.read_u16() as usize;
        let mut slots = Vec::with_capacity(num_vars);
        for _ in 0..num_vars {
            let tag = reader.read_u8();
            if tag == TAG_NONE {
                slots.push(None);
            } else {
                slots.push(Some(decode_value_with_tag(&mut reader, tag, side)));
            }
        }
        out.push((
            loc,
            fingerprint,
            level,
            Arc::new(StateMut::from_opt_values(slots)),
        ));
    }
    out
}

fn decode_value(reader: &mut Reader<'_>, side: &SideTable) -> Value {
    let tag = reader.read_u8();
    decode_value_with_tag(reader, tag, side)
}

fn decode_value_with_tag(reader: &mut Reader<'_>, tag: u8, side: &SideTable) -> Value {
    match tag {
        TAG_FALSE => Value::Bool(false),
        TAG_TRUE => Value::Bool(true),
        TAG_INT => Value::Int(reader.read_i32()),
        TAG_STR => Value::Str(Tok::from_raw(reader.read_u32())),
        TAG_MODEL => {
            let val = Tok::from_raw(reader.read_u32());
            let index = reader.read_u16();
            let ty = reader.read_u16();
            Value::Model(ModelValue { val, index, ty })
        }
        TAG_UNDEF => Value::Undef,
        TAG_NULL => Value::Null,
        TAG_INTERVAL => {
            let low = reader.read_i32();
            let high = reader.read_i32();
            Value::Interval(Interval::new(low, high))
        }
        TAG_SET => {
            let is_norm = reader.read_u8() != 0;
            let len = reader.read_u32() as usize;
            let mut elems = Vec::with_capacity(len);
            for _ in 0..len {
                elems.push(decode_value(reader, side));
            }
            if elems.is_empty() && is_norm {
                Value::set(elems, true)
            } else {
                Value::Set(Arc::new(SetEnum::new(elems, is_norm)))
            }
        }
        TAG_TUPLE => {
            let len = reader.read_u32() as usize;
            let mut elems = Vec::with_capacity(len);
            for _ in 0..len {
                elems.push(decode_value(reader, side));
            }
            if elems.is_empty() {
                Value::tuple(elems)
            } else {
                Value::Tuple(Arc::new(Tuple { elems }))
            }
        }
        TAG_RECORD_SCHEMA => {
            let schema_id = reader.read_u32();
            let shared_names = side.schemas.resolve_rcd(schema_id);
            let len = shared_names.len();
            let mut values = Vec::with_capacity(len);
            for _ in 0..len {
                values.push(decode_value(reader, side));
            }
            Value::Record(Arc::new(Record::with_shared_names(
                shared_names,
                values,
                true,
            )))
        }
        TAG_RECORD => {
            let is_norm = reader.read_u8() != 0;
            let len = reader.read_u32() as usize;
            let mut names = Vec::with_capacity(len);
            for _ in 0..len {
                names.push(Tok::from_raw(reader.read_u32()));
            }
            let mut values = Vec::with_capacity(len);
            for _ in 0..len {
                values.push(decode_value(reader, side));
            }
            if is_norm {
                let shared_names = fallback_rcd_schema(names);
                Value::Record(Arc::new(Record::with_shared_names(
                    shared_names,
                    values,
                    true,
                )))
            } else {
                Value::Record(Arc::new(Record::new(names, values, false)))
            }
        }
        TAG_FCN_INTV => {
            let low = reader.read_i32();
            let high = reader.read_i32();
            let len = reader.read_u32() as usize;
            let mut values = Vec::with_capacity(len);
            for _ in 0..len {
                values.push(decode_value(reader, side));
            }
            Value::Fcn(Arc::new(FcnRcd::from_interval(
                Interval::new(low, high),
                values,
            )))
        }
        TAG_FCN_SCHEMA => {
            let schema_id = reader.read_u32();
            let shared_dom = side.schemas.resolve_fcn(schema_id);
            let len = shared_dom.len();
            let mut values = Vec::with_capacity(len);
            for _ in 0..len {
                values.push(decode_value(reader, side));
            }
            Value::Fcn(Arc::new(FcnRcd::with_shared_domain(
                shared_dom, values, true,
            )))
        }
        TAG_FCN_DOM => {
            let is_norm = reader.read_u8() != 0;
            let len = reader.read_u32() as usize;
            let mut domain = Vec::with_capacity(len);
            for _ in 0..len {
                domain.push(decode_value(reader, side));
            }
            let mut values = Vec::with_capacity(len);
            for _ in 0..len {
                values.push(decode_value(reader, side));
            }
            if is_norm {
                if let Some(shared_dom) = fallback_dom_schema(&domain) {
                    return Value::Fcn(Arc::new(FcnRcd::with_shared_domain(
                        shared_dom, values, true,
                    )));
                }
            }
            Value::Fcn(Arc::new(FcnRcd::from_domain(domain, values, is_norm)))
        }
        TAG_SIDE => {
            let id = reader.read_u32();
            side.take(id)
        }
        other => panic!("corrupted state slab tag {other}"),
    }
}

pub fn scan_slab_locs(bytes: &[u8], out: &mut Vec<usize>) {
    let mut pos = 0usize;
    while pos + 12 <= bytes.len() {
        let mut len_arr = [0u8; 4];
        len_arr.copy_from_slice(&bytes[pos..pos + 4]);
        let payload_len = u32::from_le_bytes(len_arr) as usize;
        let mut loc_arr = [0u8; 8];
        loc_arr.copy_from_slice(&bytes[pos + 4..pos + 12]);
        out.push(u64::from_le_bytes(loc_arr) as usize);
        pos += 4 + payload_len;
    }
}
