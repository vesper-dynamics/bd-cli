# Independent ownership of bd-cli

**Accepted for the local development layout, 2026-12-16.**

Parse operation arguments and generate help and JSON discovery. Embedding this behavior in a single application would couple its tests and release policy to that host. The project therefore has an independent manifest, test entry point and history. New implementation in the Baby Dragon split.

Help, version and discovery must never dispatch. Reject conflicting and malformed arguments before domain access. Effect declarations describe behavior and grant no authority.

The tradeoff is a coordinated checkout for unpublished path dependencies. A lockfile alone does not freeze a sibling directory. The overview repository records tested revisions. Verify the local contract with `./scripts/check` and the actual consumer before changing an interface.
