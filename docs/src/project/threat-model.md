# Threat Model

This threat model covers the compiler, artifact generation, and federation
protocol. Decision D003 in `DECISIONS.md` leaves query execution,
authentication, authorization, and network policy to the host.

## System Context and Trust Boundaries

QueryFabric takes untrusted query text and emits parsed queries, bound queries,
backend analyses, SQL artifacts, and portable bundles. The main boundaries are:

- **Query text is untrusted input.** The SQL front end in
  `crates/queryfabric-dialect-sql/src/` must handle malformed and adversarial
  input without panicking.
- **Catalog state is semi-trusted input.** The binder and emitter trust the
  host to provide a coherent catalog, function registry, and relation names via
  `queryfabric_catalog`, but those inputs still influence capability
  classification, result schemas, and emitted backend SQL.
- **Federation peers are untrusted until registration succeeds.** The protocol
  surface in `crates/queryfabric-federation/src/` accepts remote registration
  attempts and later control-plane messages. The protocol delegates
  registration validation to `FederationHost::register_cluster` in
  `crates/queryfabric-federation/src/host.rs`.
- **Host execution stays out of scope.** D003 states that QueryFabric emits SQL
  or plans but does not execute queries, manage auth, or own orchestration.
  Host-owned concerns therefore include runtime authn/authz, database
  permissions, TLS termination, and network isolation.

`SECURITY.md` lists these reportable bug classes on these boundaries:

| Reportable class | Boundary |
| --- | --- |
| SQL or artifact generation bugs | QueryFabric-owned emitter and portability surfaces |
| placeholder handling and parameter propagation | QueryFabric-owned parse/bind/emit path |
| incorrect capability classification or unsafe backend emission | QueryFabric-owned analysis/emission, with host impact because the host may trust the classification |
| provenance or schema metadata mismatches | QueryFabric-owned receipts, result schemas, and bundle manifests |

## Assets

- **Emission correctness.** Placeholders must stay placeholders, and emitted
  SQL must not splice attacker-controlled values into SQL text.
- **Capability classification soundness.** A misclassified query can become a
  host-level authorization-bypass primitive if the host trusts QueryFabric's
  portable-subset or backend-support decision.
- **Provenance integrity.** Query hashes, catalog snapshot IDs, backend names,
  and artifact identities in `crates/queryfabric-ir/src/diagnostics.rs` must
  match the analysis and output.
- **Bundle integrity.** Portable bundles and artifact manifests in
  `crates/queryfabric-portability/src/` rely on deterministic BLAKE3 content
  hashes.
- **Federation registry honesty.** Hub and node actors must resist forged
  registrations, unsafe schema pushes, and misleading locality state.

## Threats by Surface

### Parser and lowering

The parser surface is `crates/queryfabric-dialect-sql/src/lib.rs`, `lower.rs`,
`lower/query.rs`, and `lower/expr.rs`. Threats here are malformed SQL causing
panics, excessive CPU work, or silent semantic degradation.

`Lowerer::emit_unsupported` in
`crates/queryfabric-dialect-sql/src/lower.rs` records structured diagnostics
instead of silently accepting unsupported constructs. The binder fails if
error diagnostics remain. The parser fuzz target is
`fuzz/fuzz_targets/parse_sql_no_panic.rs`.

The fuzz target focuses on panics. Parser crates lack explicit input-size or
complexity limits to address resource exhaustion.

### Binder, placeholders, and capability classification

The main binder surface, `crates/queryfabric-catalog/src/bind/`, faces catalog
spoofing, unsafe placeholder propagation, and incorrect capability
classification.

Placeholder handling is typed rather than string-based. The dialect normalizes
SQL placeholders into typed `ParameterRef` values in
`crates/queryfabric-dialect-sql/src/helpers.rs`. Binding constrains them in `crates/queryfabric-catalog/src/bind/params.rs` and
preserves them as `ParameterBinding` / `ParameterSchema` values in
`crates/queryfabric-ir/src/types.rs`. The binder rejects unresolved parameter
types and incompatible values instead of guessing.

QueryFabric classifies capabilities from the bound plan in
`crates/queryfabric-catalog/src/bind/query.rs` and records them in provenance
in `crates/queryfabric-catalog/src/bind/mod.rs`. If the host uses that decision
for routing or authorization, a misclassification can enable authorization
bypass.

Catalog names and function mappings remain trust inputs. QueryFabric validates
their structure, not whether host-supplied relation names or backend mappings
are safe or honest.

### Backend emission and artifact generation

`crates/queryfabric-catalog/src/render/emit.rs` and `render/helpers.rs` face
dialect-specific SQL injection, unsafe identifier rendering, incorrect
placeholder ordering, and provenance or schema metadata mismatches.

Parameter values stay out of SQL text. The emitter computes an ordered
parameter schema with `ordered_parameters(...)`, assigns positions in
`SqlRenderer`, and renders placeholders rather than values. It attaches provenance via
`.with_backend(...)` and `.with_artifact_identity(...)` in
`crates/queryfabric-catalog/src/render/emit.rs`.

Relation names, aliases, columns, CTEs, mapped function paths, ClickHouse
table targets, and timestamp type arguments pass through validation and
segment-aware rendering, not raw identifier interpolation. String values stay
parameterized or literal-escaped by type. Broader adversarial/property coverage
and review of future adapter tokens remain open.

### Import bundles and host apply

The reference host treats bundle JSON and tabular artifact bytes as untrusted.
Threats include duplicate JSON keys, oversized or malformed CSV, digest or
schema confusion, staged-object replacement, stale target revisions, replay
with changed mappings, and partial visibility during a failed transaction.

The host validates bounded bundle/profile facts before mutation, stages bytes
under their artifact digest, requires the dry-run `planDigest` and
`stagedObject` on apply, rechecks the staged bytes, and persists rows and the
receipt in one PostgreSQL transaction. Identical replay returns the original
receipt; a changed plan conflicts. Import, export, erase, DOI, and access
export routes require a verified PASETO bearer subject with the appropriate
role. Content hashes verify integrity against a trusted expected digest;
they are not signatures.

The host still lacks external identity-provider/session integration and
complete injected-failure/staging-cleanup coverage in the VM proof.

### Federation control plane

The six remote message types in `crates/queryfabric-federation/src/` are
`RegisterCluster`, `HealthPing`, `SchemaSync`, `ResourceAnnouncement`,
`CatalogRequest`, and `GetFlightEndpoint`. They are documented in
`crates/queryfabric-federation/src/lib.rs` and defined across
`messages.rs`, `schema.rs`, `hub_actor.rs`, and `node_actor.rs`.

Threats here include:

- forged or replayed registration attempts against `RegisterCluster`
- malicious `SchemaSync` requests that try to push arbitrary SQL
- dishonest or spammy `ResourceAnnouncement` traffic that pollutes locality
  state
- misleading `CatalogRequest` responses or `GetFlightEndpoint` replies from a
  compromised peer
- resource-exhaustion via repeated pings, announcements, or catalog syncs

`FederationHost::register_cluster(...)` validates registration; peers remain
untrusted until the host approves. For `SchemaSync`, `ddl_allowed(...)` in
`crates/queryfabric-federation/src/schema.rs` accepts only `CREATE` and `ALTER`
migrations before the host DDL hook runs. `ClusterNodeActor` handles only
`HealthPing`, `SchemaSync`, `CatalogRequest`, and `GetFlightEndpoint`.

The largest gap is post-registration authentication. `RegisterClusterReply`
returns an API key, but the crate does not show complete end-to-end
verification for every later message or built-in rate limiting or anti-spam
controls.

### Tokens, session helpers, and deployment

The auth helpers in `crates/queryfabric-paseto/` and
`crates/queryfabric-session/` face short secrets, malformed tokens,
wrong-scope delegation tokens, and cookie flag mistakes.

`crates/queryfabric-paseto/src/lib.rs` and `typed.rs` enforce minimum secret
length and perform typed token validation. `typed.rs` limits delegation token
lifetime (`DELEGATION_TTL_SECS = 30`). In `crates/queryfabric-session/src/lib.rs`,
session cookies always include `HttpOnly`, `Path=/`, and `SameSite`, with
optional `Secure`.

`nix/modules/queryfabric.nix` passes secrets through `LoadCredential` and runs
the service with `DynamicUser`, `NoNewPrivileges`,
`ProtectSystem=strict`, restricted address families, and a reduced system-call
surface.

### Supply chain and release inputs

Rust dependencies and Nix inputs are supply-chain risks. Mitigations rely on
lockfiles (`Cargo.lock`, `flake.lock`), per-crate build/test/fuzz gates across
`.github/workflows/` (per-crate CI) and `scripts/release.sh check` (local fuzz-target builds, not invoked as a CI fuzz
job), and the Nix `checks.audit`, `checks.deny`, and docs/build checks in
`flake.nix` (explicit RustSec exceptions are tracked in `.cargo/audit.toml`
rather than a separate external audit policy).

## Existing Mitigations Summary

- panic-focused parser and binder fuzz targets:
  `fuzz/fuzz_targets/parse_sql_no_panic.rs`,
  `fuzz/fuzz_targets/bind_portable_no_panic.rs`, and local fuzz-target build
  verification in `scripts/release.sh check` (CI does not execute fuzz runs)
- structured diagnostics for unsupported syntax and binding failures:
  `crates/queryfabric-dialect-sql/src/lower.rs`,
  `crates/queryfabric-catalog/src/bind/mod.rs`,
  `crates/queryfabric-catalog/src/render/analysis.rs`
- typed placeholder propagation and schema-checked parameter binding:
  `crates/queryfabric-dialect-sql/src/helpers.rs`,
  `crates/queryfabric-catalog/src/bind/params.rs`,
  `crates/queryfabric-ir/src/types.rs`
- provenance receipts and content-addressed artifacts:
  `crates/queryfabric-ir/src/diagnostics.rs`,
  `crates/queryfabric-catalog/src/render/emit.rs`,
  `crates/queryfabric-portability/src/bundle.rs`,
  `crates/queryfabric-content-hash/src/lib.rs`
- federation registration and DDL narrowing:
  `crates/queryfabric-federation/src/host.rs`,
  `crates/queryfabric-federation/src/schema.rs`
- systemd and secret-handling hardening for the demonstrator:
  `nix/modules/queryfabric.nix`

## Known Gaps and Planned Work

- no explicit parser or federation message size/rate limits
- broader adversarial/property coverage for the identifier/token helpers
- incomplete visible authn story for post-registration federation traffic
- no documented dependency-audit process beyond lockfiles and CI
- no external security review yet

These WP4 items are proposed in `ROADMAP.md` with no assigned implementation
phase yet; they are not current guarantees. Post-MVP extraction and graduation
work (Flight, isolated execution, and utility backlog) is tracked under
`docs/planning/syndb-generic-extractions-mvp/`, and the separate applications
checkout holds grant context and templates. Next steps are external audit
follow-up, federation hardening, and hardening guided by this threat model.
