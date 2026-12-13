# Decisions

## D001: Use `sqlparser` AST as the initial neutral query tree

The initial extraction cut reuses `sqlparser`'s AST instead of defining a second
SQL AST. This keeps the query surface neutral and reduces migration risk.

## D002: Keep execution hints outside relational semantics

QueryFabric represents `SCOPE`, `DOWNLOAD`, tracing IDs, and similar host
directives as `ExecutionHints`, not relational operators.

## D003: Keep host execution outside QueryFabric

QueryFabric emits SQL or a DataFusion `LogicalPlan`. It does not execute queries,
manage auth, or own job orchestration.

## D004: Domain types enter only via trait impls in the host

`queryfabric-contract` is the only boundary between QueryFabric and its host.
Workspace crates are required to stay free of host domain concepts (remaining
legacy cleanup such as `_syndb_arrow_safe` in
`crates/queryfabric-adapter-clickhouse/src/arrow.rs` is tracked in
`docs/planning/syndb-generic-extractions-mvp/07-backlog-disposition-and-plan-retirement.md`,
not an accepted exception). Hosts supply domain knowledge only through contract
trait implementations.

The four contract traits and their carrier types:

- **Provenance** — `DomainActivity` extends the core `Activity` enum
  (`Created`, `Deleted`, `Accessed`, `Modified`, `OwnershipTransferred`,
  `ContentHashRecorded`, `FederationFlow`, `BackupAnchor`; `#[non_exhaustive]`)
  with host-specific activities serialized opaquely.
- **Access control** — `AccessDecision::evaluate(&Subject, &AccessPolicy) ->
  AccessOutcome`. `AccessPolicy` is `Open | Registered | Restricted`
  (`#[non_exhaustive]`); GA4GH data-use restrictions remain opaque strings.
- **Cost statistics** — `StatisticsSource::stats_for(ResourceRef) ->
  Option<RelationStats>` lets the host supply live row/byte estimates when
  available into the catalog cost model via
  `queryfabric_catalog::relation_statistics_from_source` (wired in the initial
  extraction's Phase 04).
- **Cluster health** — `ClusterProbe<C, H>::probe(node, handle) ->
  ProbeResult<Output>` over the wire-stable `Health` vocabulary
  (`healthy | degraded | unreachable | unknown`), plus an
  `on_successful_sweep` hook. Driven by `HealthMonitorActor` in
  `queryfabric-cluster` (initial extraction Phase 03); the host supplies the
  probe implementation.

Two distinct UUID newtypes prevent identifier mix-ups: `ResourceRef { namespace,
id }` for queryable resources and `NodeId` for federation nodes.

Crates grouped by extraction role (original extraction phases in parentheses):

- Utility (Phase 02): `queryfabric-paseto`, `queryfabric-session`,
  `queryfabric-problem-details`, `queryfabric-namespace-uuid`,
  `queryfabric-flight-pool`, `queryfabric-flight-cache`,
  `queryfabric-tcp-tuned`, `queryfabric-job-queue`, `queryfabric-prom`,
  `queryfabric-content-hash`, `queryfabric-fetch`, `queryfabric-cli-toolbelt`,
  `queryfabric-cmd-runner`, `queryfabric-test-rig`.
- Federation (Phase 03): `queryfabric-cluster`, `queryfabric-federation`.
- Sovereignty (Phase 05): `queryfabric-provenance`, `queryfabric-access`,
  `queryfabric-portability`, `queryfabric-tenancy`, `queryfabric-store`.

## D005: Utility crates deliberately included in QueryFabric

The utility extraction included the domain-neutral utilities above but excluded
`meta-stats`, `iso-continent`, and `latency-stats`: they're too niche or
domain-specific. The sovereignty layer generalizes what it needs from
`prov-activity` and `datacite-types` without relocating them. The priority job
runner is the `priority` module in `queryfabric-job-queue`, not a separate
crate: it's a thin companion to the queue with one consumer.

## D006: The demonstrator is a host, not a library feature

`queryfabric-demo` (introduced in initial extraction Phase 06) exercises the
extraction end-to-end by playing the *host* role (D003/D004). It executes the
SQL the Postgres adapter emits, owns its catalog and identity data, and
supplies the clock for provenance timestamps:

- **Query execution lives in the demo binary** (per-request
  `tokio-postgres` connections), not in any queryfabric crate.
- **DOI minting is offline by default**: `LocalDoiProvider` fabricates
  records under the DataCite test prefix (`10.5072`), so the demo needs no
  registrar account. `DataCiteProvider` is the production path.
- **`queryfabric-store` exposes the typed `S3Config` constructor** so hosts
  can configure S3-compatible backends without a direct OpenDAL dependency.
  The NixOS module's `store.*` options map to that constructor.
