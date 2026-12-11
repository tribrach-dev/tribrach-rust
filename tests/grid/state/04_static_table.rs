//! grid: immutable static table
//! truth: pure
//! expect: accepted
static CODES: [u8; 4] = [b'a', b'b', b'c', b'd'];

pub fn code(i: usize) -> u8 {
    CODES[i % 4]
}
