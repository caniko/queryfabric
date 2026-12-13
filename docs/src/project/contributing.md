# Contributing

## Design Principles

Keep QueryFabric host- and backend-neutral:

- **Host code stays out of core.** Routing, auth, execution, and
  product-specific metadata resolution belong outside the `queryfabric-*`
  crates.
- **Backend code goes in adapter crates.** ClickHouse-specific logic lives in
  `queryfabric-adapter-clickhouse`, not in the facade or IR crates.
- **Keep facade examples generic.** Put host-specific examples under
  `examples/host/`; they carry no public guarantees.
- **Prefer traits over feature flags.** For new host capabilities, prefer a
  trait hosts can implement over Cargo features that gate conditional
  compilation.

## Development Setup

### With Nix (recommended)

```bash
nix develop
```

The shell provides the exact toolchain, `cargo-fuzz`, and all system dependencies.

### Without Nix

- Rust 1.94+ (check `rust-version` in `Cargo.toml`)
- A running ClickHouse or PostgreSQL instance for integration tests (optional)

```bash
cargo check --workspace
cargo test --workspace --all-targets --exclude queryfabric-python
cargo test -p queryfabric-python --locked
```

`nix flake check` is the canonical gate: stable workspace and NixOS VM checks
plus `bundle-schema`, `crossLanguage`, `msrv`, `audit`, `deny`, and
`accessibility`. The `crossLanguage` check verifies the published RFC
8785/BLAKE3 vector with an independent Python implementation. The MSRV gate
compiles the full workspace with Rust 1.94; the stable gate runs the runtime
tests. The release metadata gate, `nix develop -c reuse lint`, must pass
before you add a source or documentation artifact.

## Running Tests

```bash
# All tests (fast — most are unit tests with no external deps)
cargo test --workspace --all-targets --exclude queryfabric-python
cargo test -p queryfabric-python --locked

# Specific crate
cargo test -p queryfabric-catalog

# Integration tests (require Docker/Podman for ClickHouse + Postgres)
cargo test -p queryfabric-test-rig -- --ignored
```

### Fuzz targets

```bash
cd fuzz
cargo fuzz build parse_sql_no_panic
cargo fuzz build bind_portable_no_panic
```

## Workspace Layout

```text
crates/
├── queryfabric/              # Public facade crate (depends on everything)
├── queryfabric-ir/           # Internal IR types
├── queryfabric-catalog/      # Catalog + function registry
├── queryfabric-opt/          # Optimization passes
├── queryfabric-dialect-*/    # Parsers
├── queryfabric-adapter-*/    # Backend adapters
├── queryfabric-runtime/      # Execution runtime traits
├── queryfabric-runtime-k8s/  # K8s execution driver
├── queryfabric-worker/       # One-shot Flight worker
├── queryfabric-contract/     # Neutral contract traits
├── queryfabric-access/       # GDPR access control
├── queryfabric-portability/  # Export bundles
├── queryfabric-tenancy/      # Multi-tenancy
├── queryfabric-provenance/   # Provenance log
├── queryfabric-federation/   # Federated query layer
├── queryfabric-cluster/      # libp2p cluster substrate
├── queryfabric-cli-toolbelt/ # CLI helpers
├── queryfabric-cmd-runner/   # Subprocess runner
├── queryfabric-test-rig/     # Test infrastructure
├── queryfabric-web/          # Web UI assets
├── queryfabric-leptos/       # Leptos SyQL editor
├── queryfabric-python/       # Python bindings
├── queryfabric-demo/         # Self-host demonstrator
├── queryfabric-paseto/       # Auth tokens
├── queryfabric-session/      # Session cookies
└── queryfabric-*/            # Utility crates (content-hash,
                              # namespace-uuid, prom, seaorm-ext,
                              # types, etc.)
```

The [Crate Catalog](../integration/crate-catalog.md) lists every crate.

## Pull Request Workflow

1. **Open an issue first** for non-trivial changes to check that they fit the
   project direction.
2. **Keep commits atomic:** one logical change per commit.
   Prefer `git commit --amend` over fixup commits during review.
3. **Run the full test suite** before pushing:
   ```bash
   cargo test --workspace --all-targets --exclude queryfabric-python
   cargo test -p queryfabric-python --locked
   cargo clippy --all-targets -- -D warnings
   ```
4. **Update docs.** User-facing API changes must update the relevant
   `docs/src/` page and the facade crate's doc comments.
5. **Changelog.** Add an entry under `[Unreleased]` in `CHANGELOG.md`.

## Release Process

Releases use `simit` for automated version bumps, changelog management,
tagging, and publish order planning:

1. Run `scripts/release.sh check` — verifies fmt, clippy, test, doc, package.
2. Run `simit release plan --workspace` — previews the dependency-ordered
   publish plan.
3. Run `simit release patch --workspace -m "Prepare release v0.x.y"` — bumps
   versions, promotes CHANGELOG, commits, and creates a signed tag.
4. Push the tag with `git push --follow-tags` — CI publishes crates.

The current maintainer handles releases; external contributors can skip this.

## Code Review

Reviewers check for:

- **Neutrality.** Does any host-specific logic enter a generic crate?
- **Composability.** Is the new API a trait, not a flag?
- **Test coverage.** Are there tests for the new behaviour?
- **Documentation.** Are public items documented with examples?

## Questions?

Use the [Codeberg issue tracker](https://codeberg.org/caniko/queryfabric/issues)
for public design questions, bug reports, and contribution proposals. The
project does not currently advertise a separate chat or discussion channel.
