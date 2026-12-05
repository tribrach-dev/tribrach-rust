//! Iterator adapters and closures translate only as axioms, so nothing about
//! `sent` could be proved. `tribrach-rust aeneas` must refuse it (TRR0301).

pub struct Posting {
    pub account: u32,
    pub amount: i64,
}

pub fn sent(ps: &[Posting], id: u32) -> i64 {
    ps.iter().filter(|p| p.account == id && p.amount < 0).map(|p| -p.amount).sum()
}
