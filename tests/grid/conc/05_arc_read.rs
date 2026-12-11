//! grid: shared ownership, read only
//! truth: pure
//! expect: refused
use std::sync::Arc;

pub fn first(xs: Arc<Vec<u64>>) -> u64 {
    let ys = Arc::clone(&xs);
    if ys.is_empty() { 0 } else { ys[0] }
}
