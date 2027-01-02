//! Static discovery. No resource access, command execution or environment scan.
use super::{Action, Contract, Format, Records, Usage, format_names};
use serde_json::{Value, json};
use std::{ffi::OsString, fmt::Write};

/// Extend a program with a shared output row shape and discovery commands.
pub struct Catalog<'a> {
    /// Program and policies.
    pub contract: Contract<'a>,
    /// Batch row shape. Interactive verbs do not receive format options.
    pub records: &'a Records,
    /// Literal invocation examples.
    pub examples: &'a [&'a str],
}

impl Catalog<'_> {
    /// Declare all record formats and sensitivity annotations.
    pub fn describe(&self) -> Value {
        let mut doc = self.contract.describe();
        doc["formats"] = json!(format_names(Format::ALL));
        for i in 0..self.contract.program.operations.len() {
            let op = &mut doc["operations"][i];
            if op["interactive"] != true {
                op["formats"] = json!(format_names(Format::ALL));
            }
        }
        doc["rows_schema"] = self.records.schema();
        doc["examples"] = json!(self.examples);
        doc
    }

    /// Return literal completions including catalog discovery and record formats.
    /// The host supplies the active verb and long option without leading dashes.
    pub fn complete(&self, verb: Option<&str>, option: Option<&str>, prefix: &str) -> Vec<String> {
        if option == Some("format") {
            if let Some(name) = verb
                && (!self
                    .contract
                    .program
                    .operations
                    .iter()
                    .any(|o| o.name == name)
                    || self
                        .contract
                        .policies
                        .iter()
                        .any(|p| p.operation == name && p.interactive))
            {
                return Vec::new();
            }
            return format_names(Format::ALL)
                .into_iter()
                .filter(|s| s.starts_with(prefix))
                .map(str::to_owned)
                .collect();
        }
        if verb.is_none() && option == Some("completions") {
            return ["bash", "zsh", "fish"]
                .into_iter()
                .filter(|s| s.starts_with(prefix))
                .map(str::to_owned)
                .collect();
        }
        let mut words = self.contract.complete(verb, option, prefix);
        if verb.is_none() && option.is_none() {
            words.extend(
                [
                    "--examples",
                    "--schema",
                    "--man",
                    "--capabilities",
                    "--completions",
                ]
                .into_iter()
                .filter(|s| s.starts_with(prefix))
                .map(str::to_owned),
            );
        }
        words
    }

    /// Parse a batch or interactive command, generating help before dispatch.
    pub fn parse(
        &self,
        args: impl IntoIterator<Item = impl Into<OsString>>,
    ) -> Result<Action, Usage> {
        self.contract.validate()?;
        self.records.validate()?;
        let args: Vec<OsString> = args.into_iter().map(Into::into).collect();
        let mode = args.get(1).and_then(|s| s.to_str()).unwrap_or("");
        if matches!(
            mode,
            "--schema" | "--examples" | "--capabilities" | "--man" | "--completions"
        ) {
            if args.len() != if mode == "--completions" { 3 } else { 2 } {
                return Err(Usage("use one discovery option at a time".into()));
            }
            let text = match mode {
                "--schema" => format!("{}\n", self.records.schema()),
                "--examples" => format!("{}\n", self.examples.join("\n")),
                "--capabilities" => format!("{}\n", self.describe()["operations"]),
                "--man" => self.manual(),
                _ => self.completions(args[2].to_str().unwrap_or(""))?,
            };
            return Ok(Action::Display(text));
        }
        self.contract.parse_with(args, Some(self))
    }

    fn manual(&self) -> String {
        let app = self.contract.program;
        let escape = |s: &str| {
            s.replace(['\n', '\r', '"'], " ")
                .replace('\\', "\\e")
                .replace('-', "\\-")
        };
        let mut out = format!(
            ".TH \"{}\" 1\n.SH NAME\n\\&{} \\- {}\n.SH COMMANDS\n",
            escape(app.name).to_uppercase(),
            escape(app.name),
            escape(app.about)
        );
        for op in app.operations {
            let _ = writeln!(
                out,
                ".TP\n.B \\&{}\n\\&{}",
                escape(op.name),
                escape(op.about)
            );
            for o in op.options {
                let _ = writeln!(
                    out,
                    ".TP\n.B \\-\\-{}\n\\&{}",
                    escape(o.name),
                    escape(o.help)
                );
            }
            if let Some(p) = self
                .contract
                .policies
                .iter()
                .find(|p| p.operation == op.name)
            {
                for s in p.switches {
                    let _ = writeln!(
                        out,
                        ".TP\n.B \\-\\-{}\n\\&{}",
                        escape(s.name),
                        escape(s.help)
                    );
                }
            }
        }
        out.push_str(
            ".SH OUTPUT\n\\&Use \\-\\-format for batch commands. Supported formats include\n",
        );
        out.push_str(&format_names(Format::ALL).join(", "));
        out.push_str(concat!(
            "\n.SH DISCOVERY\n\\&Use \\-\\-describe to list command policies ",
            "or \\-\\-schema for row fields.\n"
        ));
        if !self.examples.is_empty() {
            out.push_str(".SH EXAMPLES\n");
            for example in self.examples {
                let _ = writeln!(out, ".PP\n\\&{}", escape(example));
            }
        }
        out
    }

    fn completions(&self, shell: &str) -> Result<String, Usage> {
        let name = self.contract.program.name;
        let mut words = self.complete(None, None, "");
        for op in self.contract.program.operations {
            words.extend(self.contract.complete(Some(op.name), None, ""));
        }
        words.extend(self.complete(None, Some("format"), ""));
        words.extend(self.complete(None, Some("completions"), ""));
        words.sort();
        words.dedup();
        // Never splice option values, environment contents or help prose into code.
        if name.starts_with('-')
            || words.iter().map(String::as_str).chain([name]).any(|s| {
                s.is_empty()
                    || !s
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
            })
        {
            return Err(Usage("unsupported shell identifier".into()));
        }
        let words = words.join(" ");
        Ok(match shell {
            "bash" => format!("complete -W '{words}' -- {name}\n"),
            "fish" => format!("complete -c {name} -f -a '{words}'\n"),
            "zsh" => format!(
                "#compdef {name}\nlocal -a choices\nchoices=({words})\n_describe 'argument' choices\n"
            ),
            _ => return Err(Usage("choose bash, zsh or fish".into())),
        })
    }
}

/// Set host-supplied JSON defaults. Explicit argv and Clap env arguments win.
pub fn with_defaults(mut cmd: clap::Command, config: &Value) -> Result<clap::Command, Usage> {
    for (key, value) in config
        .as_object()
        .ok_or_else(|| Usage("expected configuration object".into()))?
    {
        let arg = cmd
            .get_arguments()
            .find(|a| a.get_id().as_str() == key)
            .ok_or_else(|| Usage("unknown setting".into()))?;
        if value.is_null()
            || value.is_object()
            || value.is_array()
            || !arg.get_action().takes_values()
        {
            return Err(Usage("expected scalar option value".into()));
        }
        let id = arg.get_id().clone();
        let value = value
            .as_str()
            .map_or_else(|| value.to_string(), str::to_owned);
        cmd = cmd.mut_arg(id, |a| a.default_value(value));
    }
    Ok(cmd)
}

/// Host-redacted error object for stderr.
pub fn diagnostic(code: u8, message: &str) -> Value {
    let kind = if code == 2 { "usage" } else { "runtime" };
    json!({"schema": "bd.error.v1", "exit": code, "kind": kind, "message": message})
}
