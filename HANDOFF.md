# bd-cli · handoff

Updated 2027-01-02.

## True now

- Parses operations and options, and generates help, JSON discovery and
  completion for Bash, Zsh and Fish.
- bd-process uses a catalog, bd-showcase an ordinary program with policies;
  [examples/typed.rs](examples/typed.rs) shows a custom grammar.

## Broken or untested

- Completion insertion and quoting are untested in real interactive shells.

## Next

- Exercise that insertion, and keep custom grammars and discovery in sync before
  stabilizing the schema.
