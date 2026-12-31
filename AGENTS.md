# Working on bd-cli

Parse operation arguments and generate help and JSON discovery.

Follow the [shared rules](../baby-dragon/AGENTS.md). [HANDOFF.md](HANDOFF.md) says what is true now.

**Start in** [src/lib.rs](src/lib.rs) and [tests/grammar.rs](tests/grammar.rs); [ownership](docs/architecture.md).

**Rules here**

- Help, version and discovery must never dispatch.
- Reject conflicting and malformed arguments before domain access.
- Effect declarations describe behavior and grant no authority.

**Focused check** `cargo test --locked --test grammar`
