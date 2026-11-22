//! The ids of the session space's fields, as the server gives them, so a
//! `MATCH` can send ids instead of names (#51).

use std::collections::HashMap;

use crate::core::assignment::KeyValue;
use crate::core::commands::Command;
use crate::core::schema::FieldId;
use crate::core::wire;

/// The field ids a client knows for its session's space, from one epoch
/// of it. The schema only grows, so an id stays right for as long as the
/// epoch does; the server fails a request with ids from another epoch, and
/// the client starts over.
#[derive(Debug, Default)]
pub(super) struct SchemaCache {
    /// The space's epoch, from `Welcome` or `Described`. 0 if the server
    /// didn't say, and then no ids are sent.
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

    /// `command` with each field of a `MATCH` the cache knows sent by id,
    /// or `None` if it's not a `MATCH`, the cache knows none of them, or
    /// has no epoch to send.
    pub(super) fn by_id<'c>(
        &self,
        command: &Command<'c>,
    ) -> Option<Command<'c>> {
        let Command::Match { assignment, .. } = command else {
            return None;
        };
        if self.epoch == 0 {
            return None;
        }
        let (known, names): (Vec<KeyValue<'c, &str>>, Vec<_>) = assignment
            .iter()
            .partition(|kv| self.ids.contains_key(kv.key));
        if known.is_empty() {
            return None;
        }
        let by_id = known
            .iter()
            .map(|kv| KeyValue {
                key: self.ids[kv.key],
                value: kv.value,
            })
            .collect();
        Some(Command::Match {
            assignment: names,
            by_id,
            epoch: Some(self.epoch),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::commands::grammar::CommandParser;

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
        let command = CommandParser::new()
            .parse_str("MATCH {age=3, city='NYC', zone=9}")
            .unwrap();
        let Some(Command::Match {
            assignment,
            by_id,
            epoch,
        }) = cache(7, &["city", "age"]).by_id(&command)
        else {
            panic!("expected a MATCH by id");
        };
        assert_eq!(assignment, [KeyValue::new("zone", 9)]);
        assert_eq!(
            by_id,
            [
                KeyValue::new(FieldId::new(1), 3),
                KeyValue::new(FieldId::new(0), "NYC")
            ]
        );
        assert_eq!(epoch, Some(7));
    }

    /// Nothing to send by id: the command goes as it is.
    #[test]
    fn by_id_changes_nothing_it_cant() {
        let parse = |text| CommandParser::new().parse_str(text).unwrap();
        let known = cache(7, &["age"]);
        assert!(known.by_id(&parse("MATCH {zone=9}")).is_none());
        assert!(known.by_id(&parse("DESCRIBE")).is_none());
        // A server that gave no epoch can't check ids.
        assert!(cache(0, &["age"]).by_id(&parse("MATCH {age=1}")).is_none());
    }
}
