# Change history

## 0.5.0-dev · 2026-12-17 · unreleased

Add checked option conversion, joint dimension budgets and literal word quoting for Bash, Zsh and Fish.

Add row schemas, seven encodings, typed builder access, configuration defaults, diagnostic objects, manual pages and completion scripts.

## 0.5.0-dev · 2026-12-16 · unreleased

- Added switches, inclusive integer ranges, interactive verbs and literal completion from the same declarations used by help and JSON discovery.

New implementation in the Baby Dragon split.

Program supplies names, operations and single-value options to a private Clap adapter. parse takes argv including the executable. Display is ready for stdout. Run requires domain validation. Usage belongs on stderr with exit code 2. Output treats a closed pipe as normal.
