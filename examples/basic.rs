//! Minimal standalone use of bd-cli.
use bd_cli::{Operation, Program};

fn main() {
    let cli = Program {
        name: "sample",
        about: "Show a sample command",
        version: "1",
        operations: &[Operation {
            name: "list",
            about: "List samples",
            effect: "read",
            options: &[],
        }],
    };
    println!("{}", cli.describe());
}
