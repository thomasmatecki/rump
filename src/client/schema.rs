//! The ids of the session space's fields, as the server gives them, so a
//! `MATCH` or `INSERT` can send ids instead of names (#51, #78).

use std::collections::HashMap;

use crate::core::assignment::KeyValue;
use crate::core::expr::ast::BooleanExpr;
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

    /// Learns the ids in `fields`, from a reply.
    pub(super) fn learn<'a>(
        &mut self,
        fields: impl IntoIterator<Item = wire::Field<'a>>,
    ) {
        for a in fields {
            self.ids.insert(a.name().to_string(), FieldId::new(a.id()));
        }
    }

    /// Learns a `DESCRIBE` of the space: starts over if it's from another
    /// epoch than the ids known.
    pub(super) fn learn_described(&mut self, described: wire::Described<'_>) {
        if described.epoch() != self.epoch {
            *self = SchemaCache::new(described.epoch());
        }
        self.learn(described.fields());
    }

    /// `expr` with each term whose field the cache knows by id and the rest
    /// by name, and the cache's epoch if any term is by id: an `INSERT`'s
    /// expression and epoch.
    pub(super) fn bind_expr(
        &self,
        expr: BooleanExpr<String>,
    ) -> (BooleanExpr<FieldRef<String>>, Option<u64>) {
        let mut by_id = false;
        let expr = expr.map_keys(|name| match self.ids.get(&name) {
            Some(&id) => {
                by_id = true;
                FieldRef::Id(id)
            }
            None => FieldRef::Name(name),
        });
        (expr, by_id.then_some(self.epoch))
    }

    /// `expr` from [`bind_expr`](Self::bind_expr) back by name, from the
    /// ids it was bound with, so it can be bound again once they're stale.
    /// Only on that retry, so a reverse search of the ids will do.
    pub(super) fn unbind_expr(
        &self,
        expr: BooleanExpr<FieldRef<String>>,
    ) -> BooleanExpr<String> {
        expr.map_keys(|key| match key {
            FieldRef::Name(name) => name,
            FieldRef::Id(id) => self
                .ids
                .iter()
                .find_map(|(name, &known)| (known == id).then(|| name.clone()))
                .expect("bound from this cache"),
        })
    }

    /// A `MATCH` of `assignment`, with each attribute the cache knows by id
    /// and the rest by name. It carries the cache's epoch if any attribute is
    /// by id.
    pub(super) fn bind_match<'a>(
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
    use crate::core::commands::Command;
    use crate::core::commands::grammar::CommandParser;

    fn cache(epoch: u64, names: &[&str]) -> SchemaCache {
        let mut cache = SchemaCache::new(epoch);
        for (id, name) in names.iter().enumerate() {
            cache.ids.insert(name.to_string(), FieldId::new(id as u32));
        }
        cache
    }

    /// Known attributes go by id, with the epoch; the rest stay by name.
    #[test]
    fn a_match_sends_the_attributes_it_knows_by_id() {
        let assignment = [
            KeyValue::new("age", 3),
            KeyValue::new("city", "NYC"),
            KeyValue::new("zone", 9),
        ];
        assert_eq!(
            cache(7, &["city", "age"]).bind_match(&assignment),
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

    /// Nothing known: every attribute by name, and no epoch.
    #[test]
    fn a_match_it_knows_nothing_of_goes_by_name() {
        let assignment = [KeyValue::new("zone", 9)];
        assert_eq!(
            cache(7, &["age"]).bind_match(&assignment),
            Request::Match {
                assignment: vec![KeyValue::new(FieldRef::Name("zone"), 9)],
                epoch: None,
            }
        );
    }

    /// `text`'s `INSERT` expression.
    fn expr(text: &str) -> BooleanExpr<String> {
        let command = CommandParser::new().parse_str(text).unwrap();
        let Command::Insert { expr, .. } = command else {
            panic!("not an insert: {text}");
        };
        expr
    }

    /// Known terms go by id, with the epoch; the rest stay by name. Unbound,
    /// they're the expression as written.
    #[test]
    fn an_insert_sends_the_terms_it_knows_by_id() {
        let cache = cache(7, &["city", "age"]);
        let text = "INSERT age > 3 AND (city = 'NYC' OR zone = 9) MATCHING {}";
        let (bound, epoch) = cache.bind_expr(expr(text));
        let keys: Vec<_> = bound.terms().map(|t| t.key.clone()).collect();
        assert_eq!(
            keys,
            [
                FieldRef::Id(FieldId::new(1)),
                FieldRef::Id(FieldId::new(0)),
                FieldRef::Name("zone".to_string()),
            ]
        );
        assert_eq!(epoch, Some(7));
        assert_eq!(cache.unbind_expr(bound), expr(text));
    }

    /// Nothing known: every term by name, and no epoch.
    #[test]
    fn an_insert_it_knows_nothing_of_goes_by_name() {
        let text = "INSERT zone = 9 MATCHING {}";
        let (bound, epoch) = cache(7, &["age"]).bind_expr(expr(text));
        assert_eq!(bound, expr(text).map_keys(FieldRef::Name));
        assert_eq!(epoch, None);
    }
}
