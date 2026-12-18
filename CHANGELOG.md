# Changelog

## [Unreleased]

### Fixed

- Object-store workers no longer require a replicated ClickHouse password. `K8sIsolatedDriver::with_object_store_secret` projects selected Secret keys into object-store Jobs only.
- `queryfabric-adapter-clickhouse::driver` — every SELECT now carries a `query_id`, and when the caller drops a `query_arrow`/`query_json` future or a `query_arrow_stream` receiver before the query finishes, the query is killed by id (`KILL QUERY ON CLUSTER '{cluster}'`, falling back to the node that answers). ClickHouse does not cancel a silent aggregate scan when its client disconnects, so a client that went away used to leave the scan running for minutes
- `queryfabric-adapter-clickhouse::cost` — the memory estimate of a plain single-table read now honours `LIMIT`/`OFFSET` (floor of one block of rows), so a `LIMIT 1000` scan of a huge table no longer plans as Isolated
- `queryfabric-runtime-k8s` — each isolated spawn gets its own Job name (query-hash prefix plus a unique suffix) and `spawn` deletes the Job when the worker cannot be reached, so a retry no longer fails with 409 `AlreadyExists` on the failed attempt's Job

### Added

- CI workflows for `queryfabric-release` crate, PyPI publishing, and release orchestration
- `release.yml` — tag-pushed release workflow with smoke checks and crate publication
- Documentation: new mdBook config (`docs/book.toml`), narrative pages (Why QueryFabric?, user scenarios, tutorials, contributing guide, crate catalog, CLI tooling, custom adapter, Docker deployment), and reorganized sidebar navigation
- `README.md` — 'Who is this for?' audience section and links to crate catalog and user scenarios
- `CONTRIBUTING.md` — cross-reference to the new contributing guide in the documentation
- `queryfabric-runtime::util` — `spawn_traced` panic-safe background task spawner
- `queryfabric-adapter-clickhouse::arrow` — `clickhouse_arrow_safe_sql` for Arrow-compatible SQL wrapping
- `queryfabric-adapter-clickhouse::types` — `ChType`, `SimpleColumnType`, `ChType::to_arrow()` type mapping
- `queryfabric-adapter-clickhouse::driver` — `ClickHouseConfig`, `ClickHouseError`, `DynamicClient` with fallback-host retry and Arrow IPC streaming
- `queryfabric-adapter-clickhouse::cost` — ClickHouse cost model integration
- `queryfabric-cli-toolbelt::auth` — `AuthStore`, `load_auth`, `save_auth`, `load_auth_token`
- `queryfabric-cli-toolbelt::clickhouse` — `ClickHouseConnArgs` with env-var defaults
- `queryfabric-cli-toolbelt::flight` — `FlightClient` with `do_get` (feature-gated)
- `queryfabric-cli-toolbelt::k8s` — K8s resource types, kubectl helpers, `parse_quantity`
- `queryfabric-test-rig::probe` — `wait_for_tcp_port`, `WaitConfig`
- `queryfabric-test-rig::constants` — default image tags and test credentials
- `queryfabric-test-rig::docker_auth` — `resolve_registry_auth` for Docker credentials
- `queryfabric-test-rig::clickhouse` — multi-node ClickHouse test helpers (`cluster_xml`, `execute_ch`, `split_ddl_statements`)
- `queryfabric-cmd-runner::mcp` — `format_result` for MCP `CallToolResult` conversion
- `queryfabric-web::ssr` — `SsrSettings` with env-prefix parameterization and `ApiClient` SSR proxy (feature-gated)
- `queryfabric-runtime-k8s` crate — Kubernetes isolated execution driver with configurable label keys
- `queryfabric-seaorm-ext` crate — `SharedDatabaseConnection`, `I16Vec`, `UuidVec`
- `queryfabric-types` crate — validated string newtypes (`Email`, `Doi`, `CountryCode`, etc.) and portable enums (`UserType`, `OAuthProviderName`)
- `queryfabric-worker` crate — one-shot Arrow Flight worker with `QueryExecutor` trait
- `queryfabric-changelog` crate — multi-ecosystem changelog compiler with git diff parsers

### Changed

- Consumers exchanging actor, peer or Kubernetes types with QueryFabric need
  Piying 0.3.1 (`remote-bootstrap`), libp2p-identity 0.3, kube 4.2.1 and
  k8s-openapi 0.28. The Kubernetes API target remains v1.34.
- `queryfabric-paseto` enables only v4.local. Consumers using v4.public
  through the `rusty_paseto` re-export must enable that feature directly.
- **breaking:** `queryfabric-adapter-clickhouse`, `-changelog`, `-cli-toolbelt`, `-fetch`, `-store` (`s3`), `-test-rig` and `-web` (`ssr`) build reqwest with `rustls-no-provider` instead of `rustls`, so QueryFabric no longer forces aws-lc-rs and its C build on consumers (a consumer whose own reqwest enables `rustls` still gets it through feature unification). The process must install a rustls crypto provider (e.g. `rustls::crypto::ring::default_provider().install_default()`) before building a client, or reqwest panics; see Host Integration › TLS Crypto Provider. `queryfabric-test-rig` installs ring itself when no provider is set
- `queryfabric-store` — `ObjectStore::s3` initializes OpenDAL's service registry and installs its reqwest transport directly, since `opendal::install_default` only installs the transport under the aws-lc `http-transport-reqwest` feature
- The workspace `miette` dependency no longer enables `fancy`, so `queryfabric-ir` and other libraries stop pulling backtrace, textwrap, supports-* and terminal crates into services. `queryfabric-cli-toolbelt` enables it through its new default `fancy` feature
- `queryfabric-adapter-clickhouse` — `decode_arrow_ipc` yields one zero-row batch carrying the stream's schema when a response holds a schema message and no record batch (what ClickHouse returns for a query that matches no rows), so callers keep ClickHouse's own column types instead of falling back to a static schema
- `queryfabric-adapter-clickhouse` — new `decode_arrow_ipc` decodes a chunked Arrow IPC byte stream into record batches; `DynamicClient::query_arrow_stream` uses it, and `query_arrow` now collects that stream instead of buffering the whole response body
- `queryfabric-job-queue` — **breaking:** `ResultContent.bytes: Vec<u8>` is now `body: axum::body::Body`, so implementations can stream large results; the unused buffered read path (`ResultStore::read`, `JobExecutor::result_content`) is removed
- Simplify Nix flake and service-module expressions, align portability fixture
  arguments with their callers, and normalize Python and shell tooling.
- Upgrade OpenDAL dependencies to 0.58
- Upgrade Apache Arrow, Arrow Flight, and Parquet dependencies to 59.1.0
- CI: migrate all workflow runners from Codeberg shared runners to self-hosted `atlas` with Nix-based tooling
- Publish: migrate all crate publish workflows to Nix-based atlas runner with flake checks and audit/deny gates
- Flake: add `rust-overlay` input and pin input-follows for `plinth`, `treefmt-nix`, and `git-hooks`
- `simit.toml`: enable Nix runtime, PyPI publishing, nextest, and release GPG signing
- README: update CI badge from `managed+extra` to `drift`
- `queryfabric-runtime` Cargo.toml: add `tokio` and `tracing` deps
- `queryfabric-adapter-clickhouse` Cargo.toml: add `secrecy`, `serde_json`, `thiserror` deps
- `queryfabric-dioxus` `server` feature re-exports `queryfabric-web` SSR helpers (`append_query`, `ssr`, static assets, SyQL validation)
- `queryfabric-cli-toolbelt`: add `flight` and `polars` features
- `queryfabric-cmd-runner`: add `rmcp` dependency for MCP support

### Fixed

- `lag` and `lead` now reject ClickHouse preparation with a named missing-mapping
  diagnostic instead of emitting unsupported or semantically different SQL;
  PostgreSQL support remains available.
- `queryfabric-adapter-clickhouse::driver` — attach the configured `database` query parameter to every select endpoint
- `queryfabric-adapter-clickhouse::driver` — replace 3 `.expect()` in retry loop with safe error propagation

### Added

- vendored libp2p (v0.56.0, typed-builder fork) and rs-thespis (v0.19.2) under `vendor/`
- Plinth project-site definition replacing Zola website at `website/plinth-project.toml`
- Forgejo Pages deployment workflow at `.forgejo/workflows/pages.yaml`
- `plinth` flake input and restructured `docs`/`site` derivations
- grant pre-application readiness phase plan under `docs/src/planning/grant-preapplication-readiness/`
- claim evidence map and ideal project set at `docs/grants/`
- pre-commit hook config at `nix/pre-commit.nix`

### Changed

- Website migrated from Zola to Plinth project-site
- Cargo.toml: wire vendored deps via `[patch]` sections, bump pyo3/pythonize to 0.29
- Nix build: replace `website` (Zola) derivation with separate `docs` (mdBook) and `site` (Plinth) packages
- README, installation docs, and narrative bridge updated to reference Plinth
- Resource footprint benchmark numbers refreshed from local rerun
- NixOS module: harden instance `enable` checks with explicit attribute-or-false

### Added

- REUSE.toml: add `.envrc` and `article/` to SPDX path annotations

### Changed

- CI: regenerate Forgejo Pages workflow under simit management with domain validation and `atlas` runner
- simit.toml: add `[ci.pages]` section with repo and canonical domain config
- Website: refresh plinth-project site content with updated nav, features, quick-start steps, and coverage trust panel

## 0.2.0 - 2026-06-13

### Added

- self-hosting narrative, high-availability guidance, and threat model docs
- public roadmap, issue templates, and accessibility statement
- REUSE/SPDX licensing compliance with CI enforcement
- multi-instance support in the QueryFabric NixOS module (`services.queryfabric.instances.<name>`)
- reproducible footprint benchmark and deployment sizing docs
- crate-local README files and crates.io metadata for the public secondary crates
- `multi_backend.rs` example showing bind-once, analyze-many, emit-many usage
- aligned fuzzing docs around `cd queryfabric/fuzz && cargo fuzz build <target>`
- staged `scripts/release.sh` helper for local release checks, ordered crates.io
  publication, and local tagging

### Changed

- finalized the release notes for the 0.2.0 workspace cut

## 0.1.0

### Added

- stable `queryfabric` facade crate
- parser-agnostic public `ParsedQuery` and `BoundQuery` contracts
- typed result schemas, parameter schemas, diagnostics, and provenance receipts
- catalog and function-registry contracts with backend mappings
- ClickHouse and PostgreSQL adapters for the verified portable subset
- runnable quickstart, compatibility policy, migration guide, capability manifest,
  and conformance corpus
