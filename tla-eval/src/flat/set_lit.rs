use tla_flat::{BinOp, Reg, UnOp};
use tla_layout::{Domain, FiniteType, Kind};
use tla_sema::graph::{Data, Nid};
use tla_value::Value;

use super::cx::{Cx, Resolved};
use super::logic::type_of;
use super::value::{Env, Place, Res, Sv};
use crate::opcode::*;

fn value_kind_tag(value: &Value) -> u8 {
    match value {
        Value::Bool(_) => 0,
        Value::Int(_) => 1,
        Value::Str(_) => 2,
        Value::Model(m) if m.ty == 0 => 3,
        Value::Model(_) => 4,
        Value::Record(_) => 5,
        Value::Tuple(_) => 6,
        Value::Fcn(_) => 7,
        _ => 8,
    }
}

fn first_sample(ty: &FiniteType) -> Res<Value> {
    let samples = type_samples(ty)?;
    samples
        .into_iter()
        .next()
        .ok_or_else(|| "cannot sample empty type".to_string())
}

pub(super) fn type_samples(ty: &FiniteType) -> Res<Vec<Value>> {
    match ty.kind() {
        Kind::Bool => Ok(vec![Value::Bool(false)]),
        Kind::Int { low, .. } => Ok(vec![Value::Int(*low)]),
        Kind::Enum(u) => {
            let mut seen = [false; 9];
            let mut out = Vec::new();
            for elem in u.elems() {
                let tag = value_kind_tag(elem) as usize;
                if matches!(elem, Value::Model(m) if m.ty != 0)
                    || matches!(elem, Value::Record(_) | Value::Tuple(_) | Value::Fcn(_))
                {
                    out.push(elem.clone());
                } else if !seen[tag] {
                    seen[tag] = true;
                    out.push(elem.clone());
                }
            }
            if out.is_empty() {
                Err("empty enumeration type".to_string())
            } else {
                Ok(out)
            }
        }
        Kind::Subset { members, .. } => {
            if members.is_empty() {
                Ok(vec![Value::set(Vec::new(), true)])
            } else {
                Ok(vec![Value::set(vec![members[0].clone()], true)])
            }
        }
        Kind::Seq { elem, cap } => {
            if *cap == 0 {
                Ok(vec![Value::tuple(Vec::new())])
            } else {
                Ok(vec![Value::tuple(vec![first_sample(elem)?])])
            }
        }
        Kind::Record(fields) => {
            let mut names = Vec::with_capacity(fields.len());
            let mut values = Vec::with_capacity(fields.len());
            for field in fields {
                names.push(field.name);
                values.push(first_sample(&field.ty)?);
            }
            Ok(vec![Value::record(names, values, true)])
        }
        Kind::Tuple(elems) => {
            let mut values = Vec::with_capacity(elems.len());
            for elem in elems {
                values.push(first_sample(elem)?);
            }
            Ok(vec![Value::tuple(values)])
        }
        Kind::Fcn { domain, range } => {
            let val = first_sample(range)?;
            let values = vec![val; domain.len()];
            let fcn = match domain {
                Domain::Keys(u) => {
                    tla_value::fcn_rcd::FcnRcd::from_domain(u.elems().to_vec(), values, true)
                }
                Domain::Interval { low, high } => tla_value::fcn_rcd::FcnRcd::from_interval(
                    tla_value::interval::Interval::new(*low, *high),
                    values,
                ),
            };
            Ok(vec![Value::Fcn(std::sync::Arc::new(fcn))])
        }
        Kind::Union(variants) => {
            let mut out = Vec::new();
            for variant in variants {
                out.extend(type_samples(variant)?);
            }
            Ok(out)
        }
    }
}

pub(super) fn domain_key_sample(domain: &Domain) -> Option<Value> {
    match domain {
        Domain::Keys(u) => u.elems().first().cloned(),
        Domain::Interval { low, high } if low <= high => Some(Value::Int(*low)),
        Domain::Interval { .. } => None,
    }
}

pub(super) fn is_set_value(value: &Value) -> bool {
    matches!(
        value,
        Value::Set(_)
            | Value::Interval(_)
            | Value::Subset(_)
            | Value::SetOfFcns(_)
            | Value::SetOfRcds(_)
            | Value::SetOfTuples(_)
            | Value::Cup(_)
            | Value::Cap(_)
            | Value::Diff(_)
            | Value::Union(_)
    ) || crate::values::SetPredValue::of(value).is_some()
}

fn sv_samples(sv: &Sv) -> Res<Vec<Value>> {
    match sv {
        Sv::Const(v) => Ok(vec![v.clone()]),
        Sv::Reg(_, ty) | Sv::Place(Place { ty, .. }) => type_samples(ty),
    }
}

fn check_elems_comparable(elems: &[Sv]) -> Res<()> {
    let mut all = Vec::with_capacity(elems.len());
    for elem in elems {
        all.push(sv_samples(elem)?);
    }
    for i in 0..all.len() {
        for j in (i + 1)..all.len() {
            for va in &all[i] {
                for vb in &all[j] {
                    let _ = va.equals(vb).map_err(|e| e.message.clone())?;
                }
            }
        }
    }
    Ok(())
}

impl Cx<'_> {
    pub fn with_lenient_set<T>(
        &mut self,
        lenient: bool,
        body: impl FnOnce(&mut Self) -> Res<T>,
    ) -> Res<T> {
        let saved = self.lenient_set;
        self.lenient_set = lenient;
        let out = body(self);
        self.lenient_set = saved;
        out
    }

    pub fn unwrap_set_wrapper(&mut self, node: Nid, env: &Env) -> Res<(Nid, Env)> {
        self.deeper()?;
        let out = self.unwrap_set_wrapper_inner(node, env);
        self.shallower();
        out
    }

    fn unwrap_set_wrapper_inner(&mut self, node: Nid, env: &Env) -> Res<(Nid, Env)> {
        match &self.tool.sema.node(node).data {
            Data::Label(label) => self.unwrap_set_wrapper(label.body, env),
            Data::LetIn(let_in) => {
                let inner = self.bind_lets(let_in, env)?;
                self.unwrap_set_wrapper(let_in.body, &inner)
            }
            Data::OpAppl(appl) if self.tool.op_code_of(appl.operator) == 0 => {
                let op = appl.operator;
                let args = appl.operands.clone();
                if args.is_empty() {
                    if let Some((body, scope)) = env.lazy(op) {
                        return self.unwrap_set_wrapper(body, &scope);
                    }
                    if let Ok(Resolved::Body(body, inner)) = self.resolve(op, env, false) {
                        return self.unwrap_set_wrapper(body, &inner);
                    }
                } else if self.std_method(op).is_none() {
                    if let Ok((body, callee)) = self.user_op_body(op, &args, env) {
                        return self.unwrap_set_wrapper(body, &callee);
                    }
                }
                Ok((node, env.clone()))
            }
            _ => Ok((node, env.clone())),
        }
    }

    pub fn is_enum_node_env(&mut self, node: Nid, env: &Env) -> Res<bool> {
        let (core, core_env) = self.unwrap_set_wrapper(node, env)?;
        match &self.tool.sema.node(core).data {
            Data::OpAppl(appl) => {
                let opcode = self.tool.op_code_of(appl.operator);
                if opcode == OPCODE_SE {
                    return Ok(true);
                }
                if opcode == OPCODE_ITE && appl.operands.len() == 3 {
                    let t = appl.operands[1];
                    let e = appl.operands[2];
                    return Ok(self.is_enum_node_env(t, &core_env)?
                        && self.is_enum_node_env(e, &core_env)?);
                }
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    pub fn unwrap_enum_elems(&mut self, node: Nid, env: &Env) -> Res<Option<(Vec<Nid>, Env)>> {
        let (core, core_env) = self.unwrap_set_wrapper(node, env)?;
        match &self.tool.sema.node(core).data {
            Data::OpAppl(appl) if self.tool.op_code_of(appl.operator) == OPCODE_SE => {
                Ok(Some((appl.operands.clone(), core_env)))
            }
            _ => Ok(None),
        }
    }

    fn elem_in_subset_sv(&mut self, elem: &Sv, sb: &Sv, sb_ty: &FiniteType) -> Res<Reg> {
        if sb_ty.slots() == 0 {
            return Ok(self.b.konst(0));
        }
        match sb {
            Sv::Place(place) if place.ty.slots() > 1 => self.bitset_member_sv(elem, place),
            _ => {
                let (mask, ty) = self.reg_of(sb)?;
                let (_, members) = Self::subset_members(&ty)?;
                match self.bit_of(elem, &members)? {
                    Some(bit) => Ok(self.bit_test(mask, bit)),
                    None => Ok(self.b.konst(0)),
                }
            }
        }
    }

    fn validate_rhs_subset(&mut self, sb: &Sv) -> Res<FiniteType> {
        let ty =
            type_of(sb).ok_or_else(|| "the right side of SUBSETEQ is not a set".to_string())?;
        if !matches!(ty.kind(), Kind::Subset { .. }) {
            return Err("the right side of SUBSETEQ is not a set".to_string());
        }
        if ty.slots() == 1 {
            let _ = Self::subset_members(&ty)?;
        } else if ty.slots() > 1 {
            let _ = Self::subset_members_any(&ty)?;
        }
        Ok(ty)
    }

    fn subseteq_elems_vs_node(&mut self, lhs_elems: &[Sv], b: Nid, env: &Env) -> Res<Reg> {
        if let Some(set_val) = self.fold(b, env) {
            if !is_set_value(&set_val) {
                return Err("the right side of SUBSETEQ is not a set".to_string());
            }
            let mut all = self.b.konst(1);
            for elem in lhs_elems {
                let hit = self.member_const_pub(elem, &set_val)?;
                all = self.b.bin(BinOp::And, all, hit);
            }
            return Ok(all);
        }
        if let Some((rhs_nodes, rhs_env)) = self.unwrap_enum_elems(b, env)? {
            let mut rhs_elems = Vec::with_capacity(rhs_nodes.len());
            for elem in rhs_nodes {
                rhs_elems.push(self.with_lenient_set(false, |cx| cx.val(elem, &rhs_env, None))?);
            }
            check_elems_comparable(&rhs_elems)?;
            let mut all = self.b.konst(1);
            for lhs in lhs_elems {
                let mut found = self.b.konst(0);
                for rhs in &rhs_elems {
                    let hit = self.eq_sv(lhs, rhs, false)?;
                    found = self.b.bin(BinOp::Or, found, hit);
                }
                all = self.b.bin(BinOp::And, all, found);
            }
            return Ok(all);
        }
        let sb = self.with_lenient_set(false, |cx| cx.val(b, env, None))?;
        if let Sv::Const(set_val) = &sb {
            if !is_set_value(set_val) {
                return Err("the right side of SUBSETEQ is not a set".to_string());
            }
            let mut all = self.b.konst(1);
            for elem in lhs_elems {
                let hit = self.member_const_pub(elem, set_val)?;
                all = self.b.bin(BinOp::And, all, hit);
            }
            return Ok(all);
        }
        let sb = self.pick(&sb, |ty| matches!(ty.kind(), Kind::Subset { .. }))?;
        let sb_ty = self.validate_rhs_subset(&sb)?;
        let mut all = self.b.konst(1);
        for elem in lhs_elems {
            let hit = self.elem_in_subset_sv(elem, &sb, &sb_ty)?;
            all = self.b.bin(BinOp::And, all, hit);
        }
        Ok(all)
    }

    pub fn subseteq_enum_lhs(&mut self, enum_node: Nid, b: Nid, env: &Env) -> Res<Option<Reg>> {
        let (core, core_env) = self.unwrap_set_wrapper(enum_node, env)?;
        if let Data::OpAppl(appl) = &self.tool.sema.node(core).data {
            let opcode = self.tool.op_code_of(appl.operator);
            if opcode == OPCODE_ITE && appl.operands.len() == 3 {
                let (c_n, t_n, e_n) = (appl.operands[0], appl.operands[1], appl.operands[2]);
                if self.is_enum_node_env(t_n, &core_env)?
                    && self.is_enum_node_env(e_n, &core_env)?
                {
                    let cond = self.with_lenient_set(false, |cx| cx.boolean(c_n, &core_env))?;
                    let sb = self.with_lenient_set(false, |cx| cx.val(b, env, None))?;
                    let out = self.b.reg();
                    let (t_ops, ()) = self.capture_into(|cx| {
                        let r = cx.subseteq_enum_vs_sv(t_n, &core_env, &sb)?;
                        cx.b.assign(out, r);
                        Ok(())
                    })?;
                    let (e_ops, ()) = self.capture_into(|cx| {
                        let r = cx.subseteq_enum_vs_sv(e_n, &core_env, &sb)?;
                        cx.b.assign(out, r);
                        Ok(())
                    })?;
                    self.push_if(cond, t_ops, e_ops);
                    return Ok(Some(out));
                }
            }
        }
        let Some((target, lhs_env)) = self.unwrap_enum_elems(core, &core_env)? else {
            return Ok(None);
        };
        let mut lhs_elems = Vec::with_capacity(target.len());
        for elem in target {
            lhs_elems.push(self.with_lenient_set(false, |cx| cx.val(elem, &lhs_env, None))?);
        }
        check_elems_comparable(&lhs_elems)?;
        self.subseteq_elems_vs_node(&lhs_elems, b, env).map(Some)
    }

    fn subseteq_enum_vs_sv(&mut self, enum_node: Nid, enum_env: &Env, sb: &Sv) -> Res<Reg> {
        let (core, core_env) = self.unwrap_set_wrapper(enum_node, enum_env)?;
        if let Data::OpAppl(appl) = &self.tool.sema.node(core).data {
            if self.tool.op_code_of(appl.operator) == OPCODE_ITE && appl.operands.len() == 3 {
                let (c_n, t_n, e_n) = (appl.operands[0], appl.operands[1], appl.operands[2]);
                let cond = self.with_lenient_set(false, |cx| cx.boolean(c_n, &core_env))?;
                let out = self.b.reg();
                let (t_ops, ()) = self.capture_into(|cx| {
                    let r = cx.subseteq_enum_vs_sv(t_n, &core_env, sb)?;
                    cx.b.assign(out, r);
                    Ok(())
                })?;
                let (e_ops, ()) = self.capture_into(|cx| {
                    let r = cx.subseteq_enum_vs_sv(e_n, &core_env, sb)?;
                    cx.b.assign(out, r);
                    Ok(())
                })?;
                self.push_if(cond, t_ops, e_ops);
                return Ok(out);
            }
        }
        let (target, lhs_env) = self
            .unwrap_enum_elems(core, &core_env)?
            .ok_or_else(|| "internal: expected set enumeration".to_string())?;
        let mut lhs_elems = Vec::with_capacity(target.len());
        for elem in target {
            lhs_elems.push(self.with_lenient_set(false, |cx| cx.val(elem, &lhs_env, None))?);
        }
        check_elems_comparable(&lhs_elems)?;
        if let Sv::Const(set_val) = sb {
            if !is_set_value(set_val) {
                return Err("the right side of SUBSETEQ is not a set".to_string());
            }
            let mut all = self.b.konst(1);
            for elem in &lhs_elems {
                let hit = self.member_const_pub(elem, set_val)?;
                all = self.b.bin(BinOp::And, all, hit);
            }
            return Ok(all);
        }
        let sb = self.pick(sb, |ty| matches!(ty.kind(), Kind::Subset { .. }))?;
        let sb_ty = self.validate_rhs_subset(&sb)?;
        let mut all = self.b.konst(1);
        for elem in &lhs_elems {
            let hit = self.elem_in_subset_sv(elem, &sb, &sb_ty)?;
            all = self.b.bin(BinOp::And, all, hit);
        }
        Ok(all)
    }

    pub fn equal_enum_side(&mut self, a: Nid, b: Nid, env: &Env, negate: bool) -> Res<Option<Reg>> {
        let a_enum = self.unwrap_enum_elems(a, env)?;
        let b_enum = self.unwrap_enum_elems(b, env)?;
        let ((target, e_env), other_nid) = match (a_enum, b_enum) {
            (Some(l), None) => (l, b),
            (None, Some(r)) => (r, a),
            _ => return Ok(None),
        };
        let other = self.with_lenient_set(false, |cx| cx.val(other_nid, env, None))?;
        let Some(other_ty) = type_of(&other) else {
            return Ok(None);
        };
        if !matches!(other_ty.kind(), Kind::Subset { .. }) || other_ty.slots() == 0 {
            return Ok(None);
        }
        let mut elems = Vec::with_capacity(target.len());
        for elem in target {
            elems.push(self.with_lenient_set(false, |cx| cx.val(elem, &e_env, None))?);
        }
        check_elems_comparable(&elems)?;
        let (_, members) = Self::subset_members_any(&other_ty)?;
        let mut all_in = self.b.konst(1);
        for elem in &elems {
            let hit = self.elem_in_subset_sv(elem, &other, &other_ty)?;
            all_in = self.b.bin(BinOp::And, all_in, hit);
        }
        let enum_sv = if other_ty.slots() == 1 {
            let mut mask = self.b.konst(0);
            for elem in &elems {
                if let Some(bit) = self.bit_of(elem, &members)? {
                    mask = self.bit_set_mode(mask, bit, false);
                }
            }
            Sv::Reg(mask, other_ty.clone())
        } else {
            let dst = self.scratch_place(&other_ty);
            self.zeroed(&dst, 0, other_ty.slots());
            let one = self.b.konst(1);
            for elem in &elems {
                if let Some(bit) = self.bit_of(elem, &members)? {
                    self.bitset_set_bit_if(&dst, bit, one)?;
                }
            }
            Sv::Place(dst)
        };
        let eq_mask = self.eq_sv(&other, &enum_sv, false)?;
        let same = self.b.bin(BinOp::And, all_in, eq_mask);
        Ok(Some(if negate {
            self.b.un(UnOp::Not, same)
        } else {
            same
        }))
    }
}
