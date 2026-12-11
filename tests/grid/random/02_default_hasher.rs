//! grid: hasher with fixed keys
//! truth: pure
//! expect: refused
use std::collections::hash_map::DefaultHasher;
use std::hash::Hasher;

// DefaultHasher::new() always starts from the same keys, so this is
// deterministic in one Rust release.
pub fn bucket_fixed(key: u64) -> u64 {
    let mut h = DefaultHasher::new();
    h.write_u64(key);
    h.finish() % 16
}
