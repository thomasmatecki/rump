//! The ids of the session space's fields, as the server gives them, so a
//! `MATCH` can send ids instead of names (#51).

use std::collections::HashMap;

use crate::core::assignment::KeyValue;
use crate::core::request::{FieldRef, Request};
use crate::core::schema::FieldId;
use crate::core::wire;

/// The field ids a client knows for its session's space, from one epoch
/// of it. The schema only grows, so an id stays right for as long as the
/// epoch does; the server fails a request with ids from another epoch, and
/// the client starts over.
#[derive(Debug, Default)]
pub(super) struct SchemaCache {
    /// The space's epoch, from `Welcome` or `Described`.
    pub(super) epoch: u64,
    ids: HashMap<String, FieldId>,
}

impl SchemaCache {
    /// Knows no ids yet, for the space of epoch `epoch`.
    pub(super) fn new(epoch: u64) -> Self {
        SchemaCache {
            epoch,
            ids: HashMap::new(),
        }
    }

    /// The id of `name`, if the server has given it.
    #[cfg(test)]
    pub(super) fn id(&self, name: &str) -> Option<FieldId> {
        self.ids.get(name).copied()
    }

    /// Learns the ids in `attributes`, from a reply.
    pub(super) fn learn<'a>(
        &mut self,
        attributes: impl IntoIterator<Item = wire::Attribute<'a>>,
    ) {
        for a in attributes {
            self.ids.insert(a.name().to_string(), FieldId::new(a.id()));
        }
    }

    /// Learns a `DESCRIBE` of the space: starts over if it's from another
    /// epoch than the ids known.
    pub(super) fn learn_described(&mut self, described: wire::Described<'_>) {
        if described.epoch() != self.epoch {
            *self = SchemaCache::new(described.epoch());
        }
        self.learn(described.attributes());
    }

    /// A `MATCH` of `assignment`, with each field the cache knows by id
    /// and the rest by name. It carries the cache's epoch if any field is
    /// by id.
    pub(super) fn bind<'a>(
        &self,
        assignment: &[KeyValue<'a, &'a str>],
    ) -> Request<'a> {
        let mut by_id = false;
        let assignment = assignment
            .iter()
            .map(|kv| {
                let key = match self.ids.get(kv.key) {
                    Some(&id) => {
                        by_id = true;
                        FieldRef::Id(id)
                    }
                    None => FieldRef::Name(kv.key),
                };
                KeyValue {
                    key,
                    value: kv.value,
                }
            })
            .collect();
        Request::Match {
            assignment,
            epoch: by_id.then_some(self.epoch),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cache(epoch: u64, names: &[&str]) -> SchemaCache {
        let mut cache = SchemaCache::new(epoch);
        for (id, name) in names.iter().enumerate() {
            cache.ids.insert(name.to_string(), FieldId::new(id as u32));
        }
        cache
    }

    /// Known fields go by id, with the epoch; the rest stay by name.
    #[test]
    fn a_match_sends_the_fields_it_knows_by_id() {
        let assignment = [
            KeyValue::new("age", 3),
            KeyValue::new("city", "NYC"),
            KeyValue::new("zone", 9),
        ];
        assert_eq!(
            cache(7, &["city", "age"]).bind(&assignment),
            Request::Match {
                assignment: vec![
                    KeyValue::new(FieldRef::Id(FieldId::new(1)), 3),
                    KeyValue::new(FieldRef::Id(FieldId::new(0)), "NYC"),
                    KeyValue::new(FieldRef::Name("zone"), 9),
                ],
                epoch: Some(7),
            }
        );
    }

    /// Nothing known: every field by name, and no epoch.
    #[test]
    fn a_match_it_knows_nothing_of_goes_by_name() {
        let assignment = [KeyValue::new("zone", 9)];
        assert_eq!(
            cache(7, &["age"]).bind(&assignment),
            Request::Match {
                assignment: vec![KeyValue::new(FieldRef::Name("zone"), 9)],
                epoch: None,
            }
        );
    }
}
