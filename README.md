# bd-cli

<img align="right" src="assets/repo-mark.svg" alt="bd-cli repository mark: command grammar with validated branches" width="96" height="96">

Parse operation arguments and generate help and JSON discovery.

[Build & run](#try-it) · [Checks](scripts/check) · [Development checkpoint](HANDOFF.md) · [Baby Dragon](https://github.com/vesper-dynamics/baby-dragon)

Program supplies names, operations and single-value options to a private Clap adapter. parse takes argv including the executable. Display is ready for stdout. Run requires domain validation. Usage belongs on stderr with exit code 2. Output treats a closed pipe as normal.

## Try it

Use Rust 1.100.1 on Linux. This crate builds independently and has no Baby Dragon dependencies. The development version is unpublished. For a local application, add this checkout with `cargo add --path ../bd-cli`.

```sh
cargo run --locked --example basic
cargo test --locked --all-features
./scripts/check
```

Read the [working example](examples/basic.rs), [architecture](docs/architecture.md) or [current checkpoint](HANDOFF.md). Run `cargo doc --locked --no-deps --all-features` for the public API.

## Contract

Help, version and discovery must never dispatch. Reject conflicting and malformed arguments before domain access. Effect declarations describe behavior and grant no authority.

## CLI contracts for interactive and batch commands

Declare one `Program` with a verb per operation. Use `with_policies` to add a boolean switch, an inclusive unsigned range or a terminal requirement. A present switch yields `"true"`. An omitted switch has no entry. Both the command help and `--describe` carry the constraints. For interactive verbs, discovery reports `interactive: true` and an empty formats array. The parser rejects explicit `--format` on either side of that verb.

Call `Contract::complete` with the optional verb, option name without dashes and literal prefix. It returns candidates for insertion. The caller owns quoting and terminal display. See [the parser tests](tests/grammar.rs) and the [typed example](examples/typed.rs).

## Batch data and discovery

A `Catalog` combines a contract, literal examples and a `Records` schema. Call `Catalog::parse` before opening resources. `--describe` returns the extended contract. `--capabilities` lists operations and `--schema` describes row fields, nullability, sensitivity and the raw field. `--man` produces roff and `--examples` emits literal invocations. `--completions bash|zsh|fish` generates a static candidate list. For context-sensitive insertion use `Catalog::complete` with the active verb, option and prefix.

`Records::render` projects declared columns and validates a caller-bounded batch before writing anything. It can emit JSON arrays, JSON Lines, CSV, TSV, a padded table, plain tabular text or the raw column. Text modes replace control characters. Use JSON for exact strings and nulls. CSV is intended for data interchange. Treat untrusted values as text on spreadsheet import. A sensitivity annotation informs the host and does not redact data.

## Extend the grammar

`Contract::builder` exposes the underlying command. Use `bd_cli::clap` for typed positionals, groups, repeats, environment bindings or nested subcommands. `with_defaults` accepts a host-supplied JSON object of scalar option defaults. Explicit arguments override environment bindings and defaults. See [typed.rs](examples/typed.rs). Custom extensions need their own dispatch and discovery metadata. The standard parser only describes declared operations. Pass a redacted message to `diagnostic` for a machine-readable stderr payload.

## Options in interactive programs

Use `Request::value::<u16>("interval")` to convert a validated option or default. A type error names the flag without echoing the input. `Request::dimensions("width", "height", budget)` checks the product and rejects zero or overflow. Apply a separate per-axis range in the verb policy.

`Contract::complete` and `Catalog::complete` supply literal candidates. To replace a whole, unquoted word, use `Shell::Bourne.quote(value)` for Bash and ordinary Zsh or `Shell::Fish.quote(value)` for Fish. Leave quoting to the shell when the completion API expects raw candidates. Existing quoting contexts need a host parser. The [grammar tests](tests/grammar.rs) check literal arguments with installed shells using synthetic data.
