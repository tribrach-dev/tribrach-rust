//! The manifest (`tribrach.manifest.v1`) core exports.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub lean: String,
    pub owner: String,
    pub symbol: String,
    pub stamp: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub format: String,
    #[serde(default)]
    pub package: String,
    pub links: Vec<Link>,
}

impl Manifest {
    pub fn read(path: &std::path::Path) -> Result<Manifest, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let m: Manifest = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        if m.format != "tribrach.manifest.v1" {
            return Err(format!(
                "{}: format {:?}, want \"tribrach.manifest.v1\"",
                path.display(),
                m.format
            ));
        }
        Ok(m)
    }

    /// Links owned by `owner`. Old manifests may name owners `go`/`swift`; a
    /// Rust link always uses the id.
    pub fn owned<'a>(&'a self, owner: &'a str) -> impl Iterator<Item = &'a Link> + 'a {
        self.links.iter().filter(move |l| l.owner == owner)
    }
}
