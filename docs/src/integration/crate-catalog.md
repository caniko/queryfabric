# Crate Catalog

This catalog lists all 42 QueryFabric workspace crates. Start with the facade
if you're embedding the compiler.

## Facade (start here)

| Crate | `cargo add` | Purpose |
|-------|-------------|---------|
| `queryfabric` | `queryfabric` | Re-exports the stable public API: `QueryCompiler`, `parse`, `bind_and_validate`, `analyze`, `emit`, `MemoryCatalog`, `ClickHouseAdapter`, `PostgresAdapter`. Host code only needs to `use` this crate. |

## Compiler core

The facade re-exports what you need from these internal compiler crates.
Direct dependencies are rarely necessary.

| Crate | Purpose |
|-------|---------|
| `queryfabric-ir` | Backend-neutral IR types: `ParsedQuery`, `BoundQuery`, `BoundExpr`, `DataType`, `ResultSchema`, `ProvenanceReceipt`. |
| `queryfabric-catalog` | Catalog and function registry traits and the `MemoryCatalog` implementation. |
| `queryfabric-opt` | Optimization passes (federation scatter-gather planning, metadata rewrite infrastructure). |

## Dialects

| Crate | Purpose |
|-------|---------|
| `queryfabric-dialect-sql` | Generic SQL parser (PostgreSQL-flavoured). |
| `queryfabric-dialect-syql` | Parser for SyQL, a curated SQL subset for scientific query APIs. |

## Backend adapters

| Crate | Purpose |
|-------|---------|
| `queryfabric-adapter-clickhouse` | ClickHouse backend: `ClickHouseAdapter`, `ClickHouseConfig`, `DynamicClient` (Arrow-native HTTP client with fallback retry), materialized-view aware SQL emission. |
| `queryfabric-adapter-postgres` | `PostgresAdapter` emits PostgreSQL SQL. |

## Integration and deployment

| Crate | Purpose |
|-------|---------|
| `queryfabric-python` | PyO3 bindings for the same parse → bind → analyze → emit pipeline in Python. |
| `queryfabric-leptos` | Leptos (Rust WASM) components for SyQL editor widgets. |
| `queryfabric-dioxus` | Dioxus components for SyQL editor widgets, preserving the existing browser data contract. |
| `queryfabric-web` | SyQL validation helpers and static JS assets for web UIs. |
| `queryfabric-demo` | Runnable self-hosted demo of portable queries and data sovereignty over Postgres and S3. |

## Execution and runtime

| Crate | Purpose |
|-------|---------|
| `queryfabric-runtime` | Traits for execution backends (`ExecutionRuntime`, `IsolatedExecutionDriver`, `RecordBatchStream`). |
| `queryfabric-runtime-k8s` | Kubernetes `IsolatedExecutionDriver` that creates Jobs, streams Arrow Flight results, then cleans up. |
| `queryfabric-worker` | One-shot Arrow Flight worker for isolated query execution. |
| `queryfabric-job-queue` | Priority job queue backed by thespis actors with cancellation, recovery, and Axum API routes. |

## Networking

| Crate | Purpose |
|-------|---------|
| `queryfabric-federation` | Multi-node federation: resource locality, schema sync, hub/cluster actor protocol. |
| `queryfabric-cluster` | Generic actor + libp2p cluster substrate: swarm bootstrap, DHT registry, health monitoring, routing. |
| `queryfabric-flight-pool` | Lock-free Arrow Flight connection pool. |
| `queryfabric-flight-cache` | Parquet file cache for Flight query results. |
| `queryfabric-tcp-tuned` | TCP listener with performance-tuned socket options. |
| `queryfabric-store` | S3-compatible object store via OpenDAL with presigned URLs. |
| `queryfabric-fetch` | Retrying parallel HTTP downloader with backoff. |

## Data sovereignty and portability

| Crate | Purpose |
|-------|---------|
| `queryfabric-access` | Access-control tiers and GDPR rights traits (access, rectification, erasure). |
| `queryfabric-portability` | Content-addressed export bundles, DOI minting, citation metadata. |
| `queryfabric-tenancy` | Multi-tenant accounts, collections, and groups. |
| `queryfabric-provenance` | Append-only provenance activity log. |
| `queryfabric-contract` | Neutral contract traits: `AccessDecision`, `DomainActivity`, `Subject`, `ResourceRef`. |

## Auth and session management

| Crate | Purpose |
|-------|---------|
| `queryfabric-paseto` | PASETO v4.local token validation, bearer extraction. |
| `queryfabric-session` | Browser cookie helpers. |
| `queryfabric-problem-details` | RFC 7807 Problem Details for HTTP APIs. |

## CLI and test tooling

| Crate | Purpose |
|-------|---------|
| `queryfabric-cli-toolbelt` | Arrow Flight client, auth store, K8s helpers, ClickHouse connection args, subprocess runner. |
| `queryfabric-cmd-runner` | Async subprocess runner with capture and tail truncation. MCP format helpers. |
| `queryfabric-test-rig` | Docker/Podman test harness: start Postgres, ClickHouse, MinIO; probe ports; resolve registry auth. |
| `queryfabric-changelog` | Extracts changes from Git diffs and generates changelogs (unpublished). |
| `queryfabric-release` | Workspace release tooling: check, publish, and tag (unpublished). |

## Utility crates

| Crate | Purpose |
|-------|---------|
| `queryfabric-content-hash` | Deterministic BLAKE3 directory content hashing. |
| `queryfabric-namespace-uuid` | Typed UUIDv5 namespace derivation. |
| `queryfabric-prom` | Prometheus histogram helpers and registry wrapper. |
| `queryfabric-seaorm-ext` | SeaORM utilities: `SharedDatabaseConnection`, `I16Vec`, `UuidVec`. |
| `queryfabric-types` | Validated string newtypes (`Email`, `Doi`, `CountryCode`) and portable enums (`UserType`, `OAuthProviderName`). |

## What to ignore as a host author

Most crates are compiler internals or demo/deployment infrastructure. To embed
the compiler, depend on the `queryfabric` facade and, optionally, your backend's
adapter crate (e.g. `queryfabric-adapter-clickhouse`).

Crates such as `queryfabric-cluster`, `queryfabric-job-queue`, and
`queryfabric-provenance` are for deploying the self-hosted stack, not embedding
the compiler.
