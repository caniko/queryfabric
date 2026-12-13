# QueryFabric

<!-- simit:badges:start -->

![CI](https://img.shields.io/badge/CI-managed-2088ff) [![Nix](https://img.shields.io/badge/Nix-drift-5277c3)](flake.nix) [![docs](https://img.shields.io/badge/docs-enabled-6f42c1)](docs) [![crates.io](https://img.shields.io/badge/crates.io-publishable-f46623)](https://crates.io/crates/queryfabric)

<!-- simit:badges:end -->

[![REUSE status](https://api.reuse.software/badge/codeberg.org/caniko/queryfabric)](https://api.reuse.software/info/codeberg.org/caniko/queryfabric)

QueryFabric pairs a verified data-portability boundary for self-hosted
analytical services with a portable SQL/SyQL compiler. Its reference
proof exports, transfers, validates, dry-runs, and imports data in one published
tabular profile between independently configured NixOS hosts, rejecting
tampering and keeping durable receipts.

**Who is this for?** Operators and platform engineers who need a bounded,
testable migration path between self-hosted data services; scientific-platform
developers who need to parse, validate, analyze, and emit queries across
backends; and Python users who want to validate SQL or SyQL server-side.

**Release status:** QueryFabric is pre-release. The repository contains the
implementation and reproducible checks; it claims no crates.io package or
Codeberg release. The [reviewer evidence matrix](docs/src/project/evidence.md)
details the proof and its limits.

QueryFabric gives hosts a stable semantic boundary for:

- parsing SQL or downstream dialects such as SyQL into `ParsedQuery`
- binding against a catalog into `BoundQuery`
- computing capability requirements and structured diagnostics
- analyzing backend support before execution
- emitting typed backend artifacts with reproducibility metadata

The [`queryfabric`](crates/queryfabric) facade crate is the stable public API;
the modular internal crates are outside that promise.

## What QueryFabric Owns

- portable query parsing and canonicalization
- typed parameters and result schemas
- catalog and function-registry contracts
- capability analysis and backend diagnostics
- SQL emission for the verified portable subset
- provenance receipts for analysis and emission

## What Stays Out of Core

- host routing and fan-out
- auth and job orchestration
- host-specific ontology and metadata resolution
- backend execution itself

The ClickHouse adapter handles ClickHouse-specific materialized-view aggregate
wrapping and advisory diagnostics. Hosts own routing, execution, and any
metadata-driven policy for choosing which relation to query.

QueryFabric preserves SyQL directives such as `SCOPE` and `DOWNLOAD` as opaque
dialect metadata, not neutral core semantics.

## Why this matters for self-hosting

- [`crates/queryfabric-access`](crates/queryfabric-access): GDPR Art. 15, 16,
  and 17 traits for access, rectification, and erasure of generic resources.
- [`crates/queryfabric-portability`](crates/queryfabric-portability):
  content-addressed export bundles, provenance records, citation metadata, and
  DOI minting.
- [`crates/queryfabric-tenancy`](crates/queryfabric-tenancy): multi-tenant
  accounts, collections, and groups that let hosts keep ownership and isolation
  outside the compiler core.
- [`crates/queryfabric-federation`](crates/queryfabric-federation) and
  [`crates/queryfabric-cluster`](crates/queryfabric-cluster): wire-stable
  libp2p federation, routing, and health messaging between nodes.
- [`nix/modules/queryfabric.nix`](nix/modules/queryfabric.nix) and
  [`nix/tests/selfhost.nix`](nix/tests/selfhost.nix): hardened NixOS
  deployment wiring that keeps secrets out of the store, with an end-to-end VM
  test.

## Verified Portable Subset

The first public release targets a documented, test-backed subset:

- `SELECT`, `WHERE`, `GROUP BY`, `HAVING`, `ORDER BY`, `LIMIT`, `OFFSET`, `DISTINCT`
- `CASE`
- typed positional and named parameters
- `INNER`, `LEFT`, `RIGHT`, `FULL`, `CROSS` joins
- non-recursive CTEs
- derived subqueries in `FROM`
- scalar subqueries and `IN` subqueries where validated
- `UNION ALL`
- common scalar and aggregate functions through the function registry
- common analytical window functions:
  `RANK`, `DENSE_RANK`, `ROW_NUMBER`, `LAG`, `LEAD`, `FIRST_VALUE`, `LAST_VALUE`

The support matrix and conformance tests define portability, not what the parser
accepts.

## Quickstart

See [`crates/queryfabric/examples/quickstart.rs`](crates/queryfabric/examples/quickstart.rs)
for the shortest runnable example.

```rust
use queryfabric::{
    bind_and_validate_query, ClickHouseAdapter, ColumnSchema, DataType, GenericSqlDialect,
    MemoryCatalog, QueryCompiler, QueryParameters, RelationKind, RelationSchema,
};

let compiler = QueryCompiler::default();
let parsed = compiler
    .parse(&GenericSqlDialect, "SELECT record_id FROM records LIMIT 5")?;

let mut catalog = MemoryCatalog::default();
catalog.register_relation(RelationSchema {
    namespace: None,
    name: "records".into(),
    aliases: Vec::new(),
    kind: RelationKind::Table,
    columns: vec![ColumnSchema {
        name: "record_id".into(),
        data_type: DataType::Uuid,
        nullable: false,
        metadata: Default::default(),
    }],
    metadata: Default::default(),
});

let bound = bind_and_validate_query(&parsed, &catalog, &QueryParameters::default())?;
let artifact = compiler.emit(&bound, &ClickHouseAdapter, &catalog)?;
let sql = artifact.as_sql().unwrap();
assert!(sql.text.contains("FROM records"));
assert!(sql.text.contains("record_id"));
# Ok::<(), queryfabric::QueryFabricError>(())
```

[`crates/queryfabric/examples/multi_backend.rs`](crates/queryfabric/examples/multi_backend.rs)
binds one portable query once, then analyzes and emits it for both ClickHouse
and PostgreSQL.

Run the examples:

```bash
cargo run --manifest-path crates/queryfabric/Cargo.toml --example quickstart
cargo run --manifest-path crates/queryfabric/Cargo.toml --example multi_backend
```

The Python bindings in [`packages/queryfabric`](packages/queryfabric) mirror
the facade-first stages: parse, inspect parameters, bind, analyze, and emit.

## Repository Guide

- [`COMPATIBILITY.md`](COMPATIBILITY.md): semver, MSRV, backend matrix, support policy
- [`ROADMAP.md`](ROADMAP.md): public near-term, grant-scope, and later work
- [Post-MVP Plans](docs/planning/syndb-generic-extractions-mvp/README.md): Flight graduation, isolated execution, and utility crate disposition
- [`MIGRATION.md`](MIGRATION.md): moving from host-internal use to standalone QueryFabric
- [`docs/`](docs/): mdBook documentation for Codeberg Pages and local browsing
- [**Crate Catalog**](docs/src/integration/crate-catalog.md): what each of the 42 crates does
- [**User Scenarios**](docs/src/scenarios/): walkthroughs for embedding, deploying, federating, and extending
- [`website/`](website/): Plinth project-site definition for the public homepage
- [`fuzz/README.md`](fuzz/README.md): parser and binder fuzz harnesses plus seed corpora
- [`capabilities/builtin-capability-manifest.json`](capabilities/builtin-capability-manifest.json):
  machine-readable built-in backend capabilities
- [`conformance/portable-subset.json`](conformance/portable-subset.json):
  public conformance corpus for the portable subset
- [`examples/host/README.md`](examples/host/README.md): host integration notes
- [`scripts/release.sh`](scripts/release.sh): staged release helper for local checks
  (kept for fuzz and Python-binding gates; use `simit release plan --workspace` and
  `simit release patch --workspace` for version bumps, changelog, and tagging)

## Fuzzing

Enter the QueryFabric devshell for `cargo-fuzz`, then build or run targets from
`fuzz/`:

```bash
nix develop . -c bash
cd queryfabric/fuzz && cargo fuzz build parse_sql_no_panic
cd queryfabric/fuzz && cargo fuzz build bind_portable_no_panic
```

## Website and Docs

QueryFabric ships a standalone Codeberg Pages layout:

```bash
nix build .#docs
nix build .#site
plinth-project dev --config website/plinth-project.toml
cd docs && mdbook serve
```

The combined site targets `https://queryfabric.tartanoglu.com/`, with the
mdBook at `/docs/`. Until the deployment is visibly current, use the repository
checks, not the convenience demo, to judge acceptance.

## Status

The bounded single-resource migration proof is implemented; public publication
is pending. Multi-resource migration sets, typed schema rebinding,
production federation, and an embedded backend remain future work. DataFusion
and other non-SQL emitters are intentionally deferred; the artifact seam stays
open so they can be added without changing the facade. The parser and binder
fuzz harnesses in [`fuzz/`](fuzz/README.md) are part of the local release-quality
gate.
