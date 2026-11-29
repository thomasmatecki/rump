//! The server's spaces, by name.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use super::engine::{DnfEngine, Engine};
use super::lock;
use super::space::Space;

/// Owns every open [`Space`], keyed by name. Sessions share them: opening a
/// space that is already open returns the same one.
#[derive(Default)]
pub struct Registry {
    spaces: Mutex<BTreeMap<String, Arc<Space>>>,
}

impl Registry {
    /// Opens the space `name` and returns a shared reference to it. The
    /// first open loads its schema and indices into memory, where they stay
    /// for every session, not just this one. Spaces aren't stored anywhere
    /// yet, so a space that isn't open starts empty, indexed by a
    /// [`DnfEngine`]. Logs the first open.
    #[tracing::instrument(level = "debug", skip(self))]
    pub fn open(&self, name: &str) -> Arc<Space> {
        let mut spaces = lock(&self.spaces);
        let space = spaces.entry(name.to_string()).or_insert_with(|| {
            tracing::info!(
                space = name,
                engine = DnfEngine::NAME,
                "space opened"
            );
            Arc::new(Space::new(name, DnfEngine::new()))
        });
        Arc::clone(space)
    }

    /// The space `name`, if it's open. Unlike [`open`](Self::open), never
    /// creates one.
    #[tracing::instrument(level = "trace", skip(self))]
    pub fn get(&self, name: &str) -> Option<Arc<Space>> {
        let spaces = lock(&self.spaces);
        spaces.get(name).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_an_open_space_shares_it() {
        let registry = Registry::default();
        let first = registry.open("default");
        let again = registry.open("default");
        assert!(Arc::ptr_eq(&first, &again));
        assert!(!Arc::ptr_eq(&first, &registry.open("other")));
        assert_eq!(first.name, "default");
    }

    #[test]
    fn get_finds_only_open_spaces() {
        let registry = Registry::default();
        assert!(registry.get("default").is_none());
        let opened = registry.open("default");
        assert!(Arc::ptr_eq(&registry.get("default").unwrap(), &opened));
    }
}
