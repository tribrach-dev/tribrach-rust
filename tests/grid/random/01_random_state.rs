//! grid: hasher with a random seed
//! truth: impure
//! expect: refused
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;

pub fn bucket(key: u64) -> u64 {
    RandomState::new().hash_one(key) % 16
}
