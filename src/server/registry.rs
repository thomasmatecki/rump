//! The server's spaces, by name.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use super::engine::DnfEngine;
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
    /// [`DnfEngine`].
    pub fn open(&self, name: &str) -> Arc<Space> {
        let mut spaces = self.spaces.lock().unwrap_or_else(|e| e.into_inner());
        let space = spaces
            .entry(name.to_string())
            .or_insert_with(|| Arc::new(Space::new(name, DnfEngine::new())));
        Arc::clone(space)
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
}
