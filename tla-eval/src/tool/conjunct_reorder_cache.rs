use std::cell::RefCell;

use tla_sema::graph::Nid;

use crate::context::Context;
use crate::tool::ToolInner;

const CACHE_LEN: usize = 1024;

thread_local! {
    static REORDER_CACHE: RefCell<[(u64, bool); CACHE_LEN]> =
        const { RefCell::new([(0, false); CACHE_LEN]) };
}

#[inline]
fn cache_key(tool_id: u64, pred: Nid, sym_hash: u64, cutoff: bool, is_let: bool) -> u64 {
    let flags = u64::from(cutoff) | (u64::from(is_let) << 1);
    let mut x = tool_id
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(u64::from(pred.0).wrapping_mul(0xBF58_476D_1CE4_E5B9))
        ^ sym_hash.wrapping_mul(0x94D0_49BB_1331_11EB)
        ^ flags;
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    if x == 0 {
        1
    } else {
        x
    }
}

impl ToolInner {
    #[inline]
    pub(super) fn pred_may_reorder(
        &self,
        pred: Nid,
        c: &Context,
        cutoff: bool,
        is_let: bool,
    ) -> bool {
        if !self.ext_mode() {
            return false;
        }
        if !c.has_symbolic() {
            return self
                .info(pred)
                .is_none_or(super::node_info::NodeInfo::conj_may_reorder);
        }
        let key = cache_key(self.tool_id(), pred, c.sym_hash(), cutoff, is_let);
        let idx = (key as usize) & (CACHE_LEN - 1);
        let hit = REORDER_CACHE
            .try_with(|cell| {
                let table = cell.try_borrow().ok()?;
                let (k, val) = table[idx];
                (k == key).then_some(val)
            })
            .ok()
            .flatten();
        if let Some(val) = hit {
            return val;
        }
        let val = if is_let {
            self.static_let_may_reorder_in_ctx(pred, c, cutoff, false)
        } else {
            self.static_conj_may_reorder_in_ctx(pred, c, cutoff, false)
        };
        let _ = REORDER_CACHE.try_with(|cell| {
            if let Ok(mut table) = cell.try_borrow_mut() {
                table[idx] = (key, val);
            }
        });
        val
    }
}
