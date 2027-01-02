//! Define a small operation once for parsing, interactive help and discovery.
//! No function here executes an operation or terminates the calling process.
#![deny(missing_docs)]

mod discovery;
mod policy;
mod records;
/// Full builder for applications requiring nested, typed argument grammars.
pub use clap;
pub use discovery::{Catalog, diagnostic, with_defaults};
pub use records::{Column, ColumnKind, Records};

use clap::{Arg, ArgAction, Command, builder::PossibleValuesParser};
pub use policy::{Contract, Policy, Range, Switch};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    io::{self, Write},
};

/// Output requested by the user. Record encoders omit terminal decoration.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Format {
    /// Human-readable text.
    Plain,
    /// One JSON result followed by a newline.
    Json,
    /// Newline-delimited JSON.
    JsonLines,
    /// Aligned columns.
    Table,
    /// Comma-separated values.
    Csv,
    /// Tab-separated values.
    Tsv,
    /// One field per line.
    Raw,
}

impl Format {
    /// Every format, in the order used by help and discovery.
    pub const ALL: &'static [Self] = &[
        Self::Plain,
        Self::Json,
        Self::JsonLines,
        Self::Table,
        Self::Csv,
        Self::Tsv,
        Self::Raw,
    ];
    /// Formats of a program that declares no record shape.
    const BASIC: &'static [Self] = &[Self::Plain, Self::Json];

    /// Stable CLI name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Json => "json",
            Self::JsonLines => "jsonl",
            Self::Table => "table",
            Self::Csv => "csv",
            Self::Tsv => "tsv",
            Self::Raw => "raw",
        }
    }
}

fn format_names(formats: &[Format]) -> Vec<&'static str> {
    formats.iter().map(|format| format.name()).collect()
}

/// A named, single-value option. An empty choices slice allows free text.
#[derive(Clone, Copy)]
pub struct OptionSpec {
    /// Long flag without leading dashes.
    pub name: &'static str,
    /// Short explanation in help and discovery.
    pub help: &'static str,
    /// Allowed literals, in display order.
    pub choices: &'static [&'static str],
    /// Default value if omitted.
    pub default: Option<&'static str>,
}

/// One direct subcommand. Effects describe behavior, never grant permission.
#[derive(Clone, Copy)]
pub struct Operation {
    /// Verb entered on the command line.
    pub name: &'static str,
    /// Human-readable purpose.
    pub about: &'static str,
    /// Declared effect for discovery.
    pub effect: &'static str,
    /// Domain-specific long options.
    pub options: &'static [OptionSpec],
}

/// A standalone utility with one or more operations.
pub struct Program {
    /// Executable name.
    pub name: &'static str,
    /// Version reported by the executable.
    pub version: &'static str,
    /// Description of this utility.
    pub about: &'static str,
    /// Commands available in this build.
    pub operations: &'static [Operation],
}

/// An operation request whose values still require domain validation.
#[derive(Debug)]
pub struct Request {
    /// Name of the selected verb.
    pub operation: String,
    /// Requested presentation.
    pub format: Format,
    /// Explicit values and declared defaults.
    pub values: BTreeMap<&'static str, String>,
}

/// Help, version and discovery do not require application startup.
#[derive(Debug)]
pub enum Action {
    /// Render this text on stdout and return success.
    Display(String),
    /// Validate and run the operation in the host.
    Run(Request),
}

/// Diagnostic for a rejected invocation. Write to stderr and return status 2.
#[derive(Debug)]
pub struct Usage(pub String);

impl std::fmt::Display for Usage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Usage {}

impl Program {
    /// Add operation-specific presentation, switch and numeric validation.
    /// The original program stays usable without extra rules.
    pub fn with_policies<'a>(&'a self, policies: &'a [Policy]) -> Contract<'a> {
        Contract {
            program: self,
            policies,
        }
    }

    /// Report the installed command contract without touching application data.
    pub fn describe(&self) -> Value {
        let operations: Vec<_> = self
            .operations
            .iter()
            .map(|op| {
                let options: Vec<_> = op
                    .options
                    .iter()
                    .map(|option| {
                        json!({
                            "name": option.name, "help": option.help, "choices": option.choices,
                            "default": option.default
                        })
                    })
                    .collect();
                json!({"name": op.name, "about": op.about, "effect": op.effect, "options": options})
            })
            .collect();
        json!({"schema": "bd.cli.v1", "name": self.name, "version": self.version,
               "about": self.about, "formats": format_names(Format::BASIC), "operations": operations})
    }

    fn format_arg(formats: &[Format]) -> Arg {
        Arg::new("format")
            .long("format")
            .help("Select the output format")
            .value_parser(PossibleValuesParser::new(format_names(formats)))
    }

    fn command(&self, policies: &[Policy], formats: &[Format]) -> Command {
        let mut root = Command::new(self.name)
            .about(self.about)
            .version(self.version)
            .disable_help_subcommand(true)
            .arg(
                Arg::new("describe")
                    .long("describe")
                    .help("Print the command contract as JSON without running an operation")
                    .action(ArgAction::SetTrue),
            )
            .arg(Self::format_arg(formats));
        for op in self.operations {
            let mut sub = Command::new(op.name).about(op.about);
            let policy = policies.iter().find(|policy| policy.operation == op.name);
            if !policy.is_some_and(|p| p.interactive) {
                sub = sub.arg(Self::format_arg(formats));
            }
            if let Some(policy) = policy {
                for flag in policy.switches {
                    sub = sub.arg(
                        Arg::new(flag.name)
                            .long(flag.name)
                            .action(ArgAction::SetTrue)
                            .help(flag.help),
                    );
                }
                if policy.interactive {
                    sub = sub.after_help("Interactive terminal required. Omit --format.");
                }
            }
            for spec in op.options {
                let mut arg = Arg::new(spec.name).long(spec.name).help(spec.help);
                if let Some(range) =
                    policy.and_then(|p| p.ranges.iter().find(|r| r.name == spec.name))
                {
                    arg = arg.help(format!("{} ({}–{})", spec.help, range.min, range.max));
                }
                if !spec.choices.is_empty() {
                    arg = arg.value_parser(PossibleValuesParser::new(spec.choices.iter().copied()));
                }
                if let Some(default) = spec.default {
                    arg = arg.default_value(default);
                }
                sub = sub.arg(arg);
            }
            root = root.subcommand(sub);
        }
        root
    }

    /// Parse an argv sequence including `argv[0]`. Never reads the environment.
    pub fn parse(
        &self,
        args: impl IntoIterator<Item = impl Into<OsString> + Clone>,
    ) -> Result<Action, Usage> {
        self.with_policies(&[]).parse(args)
    }
}

impl Contract<'_> {
    /// Validate a full argv, including explicit output format conflicts.
    pub fn parse(
        &self,
        args: impl IntoIterator<Item = impl Into<OsString> + Clone>,
    ) -> Result<Action, Usage> {
        self.parse_with(args, None)
    }

    /// Extend with typed arguments, positionals, groups or nested subcommands.
    pub fn builder(&self) -> Result<Command, Usage> {
        self.validate()?;
        Ok(self.program.command(self.policies, Format::BASIC))
    }

    fn parse_with(
        &self,
        args: impl IntoIterator<Item = impl Into<OsString> + Clone>,
        catalog: Option<&Catalog<'_>>,
    ) -> Result<Action, Usage> {
        self.validate()?;
        let mut command = if catalog.is_some() {
            self.program
                .command(self.policies, Format::ALL)
                .after_help(concat!(
                    "Discovery options\n  --schema  --examples  --capabilities  --man  ",
                    "--completions bash|zsh|fish"
                ))
        } else {
            self.builder()?
        };
        let matches = match command.try_get_matches_from_mut(args) {
            Ok(m) => m,
            Err(e) if e.use_stderr() => return Err(Usage(e.to_string())),
            Err(e) => return Ok(Action::Display(e.to_string())),
        };
        if matches.get_flag("describe") {
            if matches.subcommand().is_some() {
                return Err(Usage("use --describe without an operation".into()));
            }
            return Ok(Action::Display(format!(
                "{}\n",
                catalog.map_or_else(|| self.describe(), Catalog::describe)
            )));
        }
        let Some((verb, args)) = matches.subcommand() else {
            return Err(Usage(command.render_help().to_string()));
        };
        let op = self
            .program
            .operations
            .iter()
            .find(|op| op.name == verb)
            .ok_or_else(|| Usage("unknown operation".into()))?;
        let mut values: BTreeMap<_, _> = op
            .options
            .iter()
            .filter_map(|spec| {
                args.get_one::<String>(spec.name)
                    .map(|value| (spec.name, value.clone()))
            })
            .collect();
        if let Some(policy) = self.policies.iter().find(|p| p.operation == verb) {
            if policy.interactive && matches.contains_id("format") {
                return Err(Usage(
                    "interactive operations do not accept --format".into(),
                ));
            }
            for range in policy.ranges {
                if let Some(value) = values.get(range.name) {
                    range.parse(value)?;
                }
            }
            for flag in policy.switches {
                if args.get_flag(flag.name) {
                    values.insert(flag.name, "true".to_string());
                }
            }
        }
        let global = matches.get_one::<String>("format");
        let local = args.try_get_one::<String>("format").ok().flatten();
        if global.is_some() && local.is_some() {
            return Err(Usage("use --format once".into()));
        }
        let format = global
            .or(local)
            .and_then(|name| Format::ALL.iter().find(|format| format.name() == name))
            .copied()
            .unwrap_or(Format::Plain);
        Ok(Action::Run(Request {
            operation: verb.into(),
            format,
            values,
        }))
    }
}

/// Emit a complete result. A downstream reader closing early is a normal pipeline exit.
pub fn output(mut destination: impl Write, text: &str) -> io::Result<()> {
    match destination
        .write_all(text.as_bytes())
        .and_then(|_| destination.flush())
    {
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

impl Request {
    /// Read an option or default as a domain type. Never echo raw values in diagnostics.
    pub fn value<T: std::str::FromStr>(&self, name: &str) -> Result<T, Usage> {
        self.values
            .get(name)
            .ok_or_else(|| Usage(format!("missing --{name}")))?
            .parse()
            .map_err(|_| Usage(format!("invalid --{name}")))
    }
    /// Checked two-dimensional request, before allocating a grid or opening a terminal.
    pub fn dimensions(
        &self,
        width: &str,
        height: &str,
        max_cells: usize,
    ) -> Result<(usize, usize), Usage> {
        let w: usize = self.value(width)?;
        let h: usize = self.value(height)?;
        if w == 0 || h == 0 || w.checked_mul(h).is_none_or(|n| n > max_cells) {
            return Err(Usage(format!(
                "expected positive dimensions within {max_cells} cells"
            )));
        }
        Ok((w, h))
    }
}

/// Shell dialect for replacing one entire, unquoted argument in a completion UI.
#[derive(Clone, Copy)]
pub enum Shell {
    /// Bash or Zsh with ordinary single-quote syntax.
    Bourne,
    /// Fish with backslash escapes inside single quotes.
    Fish,
}
impl Shell {
    /// Quote a literal completion. This returns a replacement word for review,
    /// never a program. Reject control characters and directional overrides.
    pub fn quote(self, literal: &str) -> Result<String, Usage> {
        if literal
            .chars()
            .any(|c| c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        {
            return Err(Usage("invalid completion text".into()));
        }
        let body = match self {
            Self::Bourne => literal.replace('\'', "'\\''"),
            Self::Fish => literal.replace('\\', "\\\\").replace('\'', "\\'"),
        };
        Ok(format!("'{body}'"))
    }
}
