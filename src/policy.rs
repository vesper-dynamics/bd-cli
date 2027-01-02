//! Optional command policies. The host chooses when to acquire a terminal.
//! Discovery, completion and usage validation never touch domain resources.
use super::{Format, Program, Usage, format_names};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Inclusive integer constraint on an existing option.
pub struct Range {
    /// Long option name.
    pub name: &'static str,
    /// Lowest valid value.
    pub min: u64,
    /// Highest valid value.
    pub max: u64,
}

impl Range {
    pub(super) fn parse(&self, text: &str) -> Result<u64, Usage> {
        text.parse()
            .ok()
            .filter(|v| (self.min..=self.max).contains(v))
            .ok_or_else(|| Usage(format!("--{} must be {}–{}", self.name, self.min, self.max)))
    }
}

/// A valueless option. A present flag has the value "true" in the request.
pub struct Switch {
    /// Long option name.
    pub name: &'static str,
    /// Human-readable purpose.
    pub help: &'static str,
}

/// Extra constraints for a single verb.
pub struct Policy {
    /// Verb in the associated Program.
    pub operation: &'static str,
    /// True when --format is inapplicable and the host must check the TTY.
    pub interactive: bool,
    /// Non-repeating flags.
    pub switches: &'static [Switch],
    /// Validation for integer options and defaults.
    pub ranges: &'static [Range],
}

/// A program and the policies used for its parser and discovery.
pub struct Contract<'a> {
    pub(super) program: &'a Program,
    pub(super) policies: &'a [Policy],
}

fn invalid_name(name: &str) -> bool {
    matches!(name, "help" | "format" | "version" | "describe" | "")
        || name.starts_with('-')
        || name.chars().any(char::is_whitespace)
}

impl Contract<'_> {
    /// Check declarations before giving them to the parser.
    pub fn validate(&self) -> Result<(), Usage> {
        // Keep declaration errors out of Clap's internal assertion paths.
        let mut verbs = BTreeSet::new();
        for op in self.program.operations {
            if op.name.is_empty() || op.name.starts_with('-') || !verbs.insert(op.name) {
                return Err(Usage("invalid or duplicate operation".into()));
            }
            let mut names = BTreeSet::new();
            for spec in op.options {
                if invalid_name(spec.name) || !names.insert(spec.name) {
                    return Err(Usage("invalid or duplicate option".into()));
                }
                if !spec.choices.is_empty()
                    && spec.default.is_some_and(|v| !spec.choices.contains(&v))
                {
                    return Err(Usage("default is outside option choices".into()));
                }
            }
        }
        let mut seen = BTreeSet::new();
        for p in self.policies {
            let op = self
                .program
                .operations
                .iter()
                .find(|op| op.name == p.operation)
                .ok_or_else(|| Usage("policy refers to unknown operation".into()))?;
            if !seen.insert(p.operation) {
                return Err(Usage("duplicate operation policy".into()));
            }
            let mut fields = BTreeSet::new();
            for flag in p.switches {
                if !fields.insert(flag.name)
                    || invalid_name(flag.name)
                    || op.options.iter().any(|spec| spec.name == flag.name)
                {
                    return Err(Usage("conflicting switch".into()));
                }
            }
            for range in p.ranges {
                let spec = op
                    .options
                    .iter()
                    .find(|spec| spec.name == range.name)
                    .ok_or_else(|| Usage("range refers to unknown option".into()))?;
                if !fields.insert(range.name) || range.min > range.max || !spec.choices.is_empty() {
                    return Err(Usage("invalid or conflicting range".into()));
                }
                if let Some(default) = spec.default {
                    range.parse(default)?;
                }
            }
        }
        Ok(())
    }

    /// Include constraints and terminal requirements in the base v1 description.
    pub fn describe(&self) -> Value {
        let mut doc = self.program.describe();
        for (i, op) in self.program.operations.iter().enumerate() {
            if let Some(p) = self.policies.iter().find(|p| p.operation == op.name) {
                let row = &mut doc["operations"][i];
                row["interactive"] = json!(p.interactive);
                row["formats"] = if p.interactive {
                    json!([])
                } else {
                    json!(format_names(Format::BASIC))
                };
                row["switches"] = Value::Array(
                    p.switches
                        .iter()
                        .map(|f| json!({"name":f.name,"help":f.help}))
                        .collect(),
                );
                for (n, option) in op.options.iter().enumerate() {
                    if let Some(range) = p.ranges.iter().find(|r| r.name == option.name) {
                        row["options"][n]["range"] = json!({"min":range.min,"max":range.max});
                    }
                }
            }
        }
        doc
    }

    /// Return literal prefix matches for a verb, option or its finite values.
    /// A front end owns quoting and insertion. No shell text is evaluated.
    pub fn complete(&self, verb: Option<&str>, option: Option<&str>, prefix: &str) -> Vec<String> {
        let mut choices = Vec::new();
        if let Some(name) = verb {
            let Some(op) = self.program.operations.iter().find(|o| o.name == name) else {
                return choices;
            };
            let policy = self.policies.iter().find(|p| p.operation == name);
            if let Some(key) = option {
                if key == "format" && !policy.is_some_and(|p| p.interactive) {
                    choices.extend(format_names(Format::BASIC).into_iter().map(str::to_owned));
                } else if let Some(spec) = op.options.iter().find(|s| s.name == key) {
                    choices.extend(spec.choices.iter().map(|s| s.to_string()));
                }
            } else {
                choices.extend(op.options.iter().map(|s| format!("--{}", s.name)));
                if let Some(p) = policy {
                    choices.extend(p.switches.iter().map(|s| format!("--{}", s.name)));
                }
                if !policy.is_some_and(|p| p.interactive) {
                    choices.push("--format".into());
                }
                choices.push("--help".into());
            }
        } else {
            choices.extend(self.program.operations.iter().map(|op| op.name.to_owned()));
            choices.extend([
                "--help".into(),
                "--describe".into(),
                "--version".into(),
                "--format".into(),
            ]);
        }
        choices.retain(|s| s.starts_with(prefix));
        choices
    }
}
