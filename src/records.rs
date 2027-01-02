//! Deterministic record projection and batch output.
use crate::{Format, Usage};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use unicode_width::UnicodeWidthStr;

/// Scalar JSON type of a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnKind {
    /// Whole number.
    Integer,
    /// Any JSON number.
    Number,
    /// Text.
    String,
    /// True or false.
    Boolean,
}

impl ColumnKind {
    /// Stable name in the row schema.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Integer => "integer",
            Self::Number => "number",
            Self::String => "string",
            Self::Boolean => "boolean",
        }
    }

    fn accepts(self, value: &Value) -> bool {
        match self {
            Self::Integer => value.is_u64() || value.is_i64(),
            Self::Number => value.is_number(),
            Self::String => value.is_string(),
            Self::Boolean => value.is_boolean(),
        }
    }
}

/// A column in the public output contract.
pub struct Column {
    /// Stable key.
    pub key: &'static str,
    /// Scalar JSON type.
    pub kind: ColumnKind,
    /// Whether null is legal.
    pub nullable: bool,
    /// Mark columns for host review before sharing.
    pub sensitive: bool,
    /// Meaning or units.
    pub description: &'static str,
}

/// Row metadata and raw field shared by all record encoders.
pub struct Records {
    /// Stable order.
    pub columns: &'static [Column],
    /// Single field for raw mode.
    pub raw: &'static str,
}

impl Records {
    /// Validate the schema before dispatch.
    pub fn validate(&self) -> Result<(), Usage> {
        let mut keys = BTreeSet::new();
        for c in self.columns {
            if c.key.is_empty()
                || !c
                    .key
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                || !keys.insert(c.key)
            {
                return Err(Usage("invalid or duplicate column".into()));
            }
        }
        if !keys.contains(self.raw) {
            return Err(Usage("unknown raw field".into()));
        }
        Ok(())
    }

    /// Describe individual rows, independently of any enclosing report.
    pub fn schema(&self) -> Value {
        let fields: Vec<_> = self
            .columns
            .iter()
            .map(|c| {
                json!({
                    "name": c.key, "type": c.kind.name(), "nullable": c.nullable,
                    "sensitive": c.sensitive, "description": c.description,
                })
            })
            .collect();
        json!({"schema":"bd.rows.v1","fields":fields,"raw":self.raw})
    }

    /// Check a bounded batch before emitting data. Ignore undeclared keys.
    pub fn render(&self, rows: &[Value], format: Format) -> Result<String, Usage> {
        self.validate()?;
        let mut projected = Vec::new();
        for row in rows {
            let mut object = serde_json::Map::new();
            for c in self.columns {
                let Some(v) = row.get(c.key) else {
                    return Err(Usage(format!("missing {}", c.key)));
                };
                if !(c.kind.accepts(v) || c.nullable && v.is_null()) {
                    return Err(Usage(format!("invalid {}", c.key)));
                }
                object.insert(c.key.into(), v.clone());
            }
            projected.push(Value::Object(object));
        }
        match format {
            Format::Json => return Ok(format!("{}\n", Value::Array(projected))),
            Format::JsonLines => return Ok(projected.iter().map(|r| format!("{r}\n")).collect()),
            Format::Raw => {
                return Ok(projected
                    .iter()
                    .map(|r| format!("{}\n", cell(&r[self.raw])))
                    .collect());
            }
            _ => {}
        }

        let mut lines = vec![
            self.columns
                .iter()
                .map(|c| c.key.to_owned())
                .collect::<Vec<_>>(),
        ];
        for row in projected {
            lines.push(self.columns.iter().map(|c| cell(&row[c.key])).collect());
        }
        let widths: Vec<_> = (0..self.columns.len())
            .map(|i| lines.iter().map(|r| r[i].width()).max().unwrap_or(0))
            .collect();
        let mut out = String::new();
        for row in lines {
            for (i, s) in row.iter().enumerate() {
                if i > 0 {
                    out.push_str(match format {
                        Format::Csv => ",",
                        Format::Table => "  ",
                        _ => "\t",
                    });
                }
                if format == Format::Csv {
                    out.push('"');
                    out.push_str(&s.replace('"', "\"\""));
                    out.push('"');
                } else {
                    out.push_str(s);
                    if format == Format::Table && i + 1 < row.len() {
                        out.push_str(&" ".repeat(widths[i] - s.width()));
                    }
                }
            }
            out.push('\n');
        }
        Ok(out)
    }
}

fn cell(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s
            .chars()
            .map(|c| {
                if c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}') {
                    '�'
                } else {
                    c
                }
            })
            .collect(),
        _ => v.to_string(),
    }
}
