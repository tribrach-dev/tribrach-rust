/// One catalogue entry.
pub struct Entry {
    pub pinned: bool,
    pub checksum_matched: bool,
}

/// An entry is trusted when its download is pinned to a release tag and its
/// checksum matched the catalogue's.
//tribrach:link CatalogTrust.trusted
pub fn trusted(e: &Entry) -> bool {
    e.pinned && e.checksum_matched
}
