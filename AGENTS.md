# Working on bd-cli

Parse operation arguments and generate help and JSON discovery.

1. Check `git status -sb`, recent commits and [HANDOFF.md](HANDOFF.md). Preserve local work.
2. Start in [src/lib.rs](src/lib.rs) and [tests/grammar.rs](tests/grammar.rs). Read [ownership](docs/architecture.md) when the change touches another subsystem. Keep requests narrow and examples synthetic.
3. Help, version and discovery must never dispatch. Reject conflicting and malformed arguments before domain access. Effect declarations describe behavior and grant no authority.
4. Keep modules focused. Use a `//!` ownership header, Rustdoc for public APIs, blank lines between decisions and comments explaining constraints or unusual behavior. Format with Rustfmt.
5. Run `./scripts/check`. Check callers for changed behavior and document any missed coverage. Never collect credentials, personal logs or session material as test data.
6. Review the staged diff. Include `Agent:` and `Requested-by:` trailers on each commit. Keep commits local unless publishing is explicitly requested.

Next design question — Exercise completion insertion and quoting across interactive shells. Keep custom grammar extensions and automatic discovery in sync before stabilizing the schema.
