# bd-cli checkpoint · 2026-12-17

Add checked option conversion, joint dimension budgets and literal word quoting for Bash, Zsh and Fish.

Start at [records.rs](src/records.rs) and [discovery.rs](src/discovery.rs) for a batch operation. See [typed.rs](examples/typed.rs) for a custom grammar. bdprocess uses a catalog. bdshowcase uses an ordinary program with policies.

**Development branch.** Parse operation arguments and generate help and JSON discovery.

Read [src/lib.rs](src/lib.rs) and [tests/grammar.rs](tests/grammar.rs) for the current contract. Use `./scripts/check` for formatting, type checks, Clippy, tests, Rustdoc and the example. The ecosystem checkpoint tracks the separate archive consumer test.

Read [policy.rs](src/policy.rs) for verb-specific constraints and completion. Run `cargo test --locked --test grammar` and check bdprocess help and discovery together.

**Next investigation.** Exercise completion insertion and quoting across interactive shells. Keep custom grammar extensions and automatic discovery in sync before stabilizing the schema.
