//! Replies printed as the server's console prints them.

use std::fmt;

use crate::core::decimal::Decimal;
use crate::core::document::write_documents;
use crate::core::value::ValueRef;
use crate::core::wire;

/// A reply as the server's console prints it: `<<inserted`, the documents,
/// the schema, or `error: …`.
pub struct Printed<'a>(pub wire::Response<'a>);

impl fmt::Display for Printed<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let response = self.0;
        if response.reply_as_inserted().is_some() {
            f.write_str("<<inserted")
        } else if let Some(documents) = response.reply_as_documents() {
            write_documents(
                f,
                documents.documents().iter().map(PrintedDocument),
            )
        } else if let Some(described) = response.reply_as_described() {
            // By name, as the server's console prints them; they come in id
            // order.
            let mut fields: Vec<_> = described.fields().iter().collect();
            fields.sort_by_key(|a| a.name());
            writeln!(f, "<<{{")?;
            writeln!(f, "    fields={{")?;
            for a in fields {
                let ty = match a.kind() {
                    wire::FieldType::Integer => "integer".to_string(),
                    wire::FieldType::Boolean => "boolean".to_string(),
                    wire::FieldType::Decimal => {
                        format!("decimal({})", a.scale())
                    }
                    _ => "string".to_string(),
                };
                writeln!(f, "        {}=({ty})", a.name())?;
            }
            writeln!(f, "    }}")?;
            write!(f, "}}")
        } else if let Some(failed) = response.reply_as_failed() {
            write!(f, "error: {}", failed.message())
        } else {
            write!(f, "error: unexpected reply {:?}", response.reply_type())
        }
    }
}

/// `{k=v, …}`, as a stored document prints.
struct PrintedDocument<'a>(wire::Document<'a>);

impl fmt::Display for PrintedDocument<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{{")?;
        for (i, attribute) in
            self.0.attributes().into_iter().flatten().enumerate()
        {
            if i > 0 {
                write!(f, ", ")?;
            }
            let value = if let Some(i) = attribute.int() {
                ValueRef::Integer(i)
            } else if let Some(s) = attribute.string() {
                ValueRef::String(s)
            } else if let Some(b) = attribute.bool() {
                ValueRef::Boolean(b)
            } else if let Some(d) = attribute
                .decimal()
                .and_then(|d| Decimal::new(d.digits(), d.places()))
            {
                ValueRef::Decimal(d)
            } else {
                return write!(f, "{}=?", attribute.key());
            };
            write!(f, "{}={value}", attribute.key())?;
        }
        write!(f, "}}")
    }
}
