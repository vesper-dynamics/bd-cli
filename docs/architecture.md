# Command-line framework ownership

Program supplies names, operations and single-value options to a private Clap adapter. parse takes argv including the executable. Display is ready for stdout. Run requires domain validation. Usage belongs on stderr with exit code 2. Output treats a closed pipe as normal.

## Invariant

Help, version and discovery must never dispatch. Reject conflicting and malformed arguments before domain access. Effect declarations describe behavior and grant no authority.

## Change one behavior

Start with [src/lib.rs](../src/lib.rs). Reproduce it in [tests/grammar.rs](../tests/grammar.rs) before changing the implementation. Run `cargo run --locked --example basic` for a small working example.

Direct sibling dependencies in the manifest — None. Other packages resolve through Cargo.lock.

## CLI contracts for interactive and batch commands

[Policy validation](../src/policy.rs) runs before dispatch. The contract checks option collisions, defaults, range bounds and duplicate policies. The host decides when to open a screen. Discovery, validation and completion can run without a terminal. A client should check each operation's formats before choosing JSON.

## Current integration

Start at [records.rs](../src/records.rs) and [discovery.rs](../src/discovery.rs) for a batch operation. See [typed.rs](../examples/typed.rs) for a custom grammar. bdprocess uses a catalog. bdshowcase uses an ordinary program with policies.
