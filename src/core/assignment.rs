//! The input side of a match: attributes giving values to fields, describing
//! one event or item.

use crate::core::value::ValueRef;

/// One attribute of a `MATCH`: a key and a value borrowed from the query text.
/// The parser's keys are field names, `&str` pointing into the same text. A
/// space swaps each name for its [`FieldId`](crate::core::schema::FieldId),
/// which has nothing to borrow from, so the key is held by value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyValue<'a, K> {
    pub key: K,
    pub value: ValueRef<'a>,
}

impl<'a, K> KeyValue<'a, K> {
    pub fn new(key: K, value: impl Into<ValueRef<'a>>) -> Self {
        Self {
            key,
            value: value.into(),
        }
    }
}
