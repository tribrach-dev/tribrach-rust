//! An extension catalogue: every path that reads its entries must apply the
//! trust rule (`CatalogTrust.trusted`). `tribrach-rust calls --check` fails a
//! path that reads them without it.

mod trust;

pub use trust::{trusted, Entry};

/// The entries a client reads, before trust is decided.
pub struct Catalog {
    entries: Vec<Entry>,
}

impl Catalog {
    pub fn new(entries: Vec<Entry>) -> Self {
        Catalog { entries }
    }

    /// Every entry, trusted or not.
    //tribrach:guard CatalogTrust.trusted
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The entries a client may download.
    pub fn downloadable(&self) -> Vec<&Entry> {
        self.entries().iter().filter(|e| trusted(e)).collect()
    }

    /// How many entries there are; counting reveals nothing an entry holds.
    //tribrach:exempt CatalogTrust.trusted
    pub fn count(&self) -> usize {
        self.entries().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_trusted_entries_download() {
        let c = Catalog::new(vec![
            Entry {
                pinned: true,
                checksum_matched: true,
            },
            Entry {
                pinned: false,
                checksum_matched: true,
            },
        ]);
        assert_eq!(c.downloadable().len(), 1);
        assert_eq!(c.count(), 2);
    }
}
