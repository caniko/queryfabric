# High Availability

QueryFabric has high-availability building blocks, not a complete
fault-tolerant federated service. This chapter separates current behavior from
**planned WP2 work** for the NGI Fediversity grant application.

## Scope and current boundary

1. The **demo service** (`crates/queryfabric-demo`) is the runnable
   self-hosted application documented in
   [Self-hosting on NixOS](./self-hosting-nixos.md).
2. The **federation substrate** (`crates/queryfabric-cluster`,
   `crates/queryfabric-federation`) provides health probing, resource
   locality, schema sync, and a hub/node actor protocol.

The demo exposes federation identity at `GET /federation/status` but does not
instantiate the federation hub or cluster actors
(`crates/queryfabric-demo/src/http.rs`,
`crates/queryfabric-federation/src/hub_actor.rs`,
`crates/queryfabric-federation/src/node_actor.rs`).

## Deployment topologies

### Topology 1: single demo node

The NixOS chapter and module support one `queryfabric-demo` process, one
Postgres database, and either an S3 backend or the non-durable in-memory
object store
(`docs/src/deployment/self-hosting-nixos.md`,
`nix/modules/queryfabric.nix`,
`crates/queryfabric-demo/src/main.rs`,
`crates/queryfabric-demo/src/config.rs`).

What survives a demo-process restart:

- Postgres-backed dataset state survives because the demo reconnects per
  operation and seeds idempotently with `CREATE TABLE IF NOT EXISTS` and
  `ON CONFLICT DO NOTHING`
  (`crates/queryfabric-demo/src/db.rs`).
- S3-backed export bundles survive because they live outside the process
  (`crates/queryfabric-demo/src/main.rs`,
  `crates/queryfabric-demo/src/sovereignty.rs`).
- systemd restarts the service on failure with `Restart=on-failure` and
  `RestartSec=2` (`nix/modules/queryfabric.nix`).

What does not survive a demo-process restart:

- Provenance history lives in an in-process
  `VecProvenanceStore` (`crates/queryfabric-demo/src/main.rs`,
  `crates/queryfabric-demo/src/http.rs`).
- Resource ownership lives in an in-process
  `InMemoryOwnership` map (`crates/queryfabric-demo/src/main.rs`,
  `crates/queryfabric-demo/src/http.rs`).

The demo is **restartable**, not fully stateless.

### Topology 2: multiple demo instances behind a host load balancer

The demo has no HTTP session state. Its queryable dataset lives in shared
Postgres, and export artifacts can live in shared S3
(`crates/queryfabric-demo/src/http.rs`,
`crates/queryfabric-demo/src/db.rs`,
`crates/queryfabric-demo/src/main.rs`).

Provenance (`VecProvenanceStore`) and ownership (`InMemoryOwnership`) are
node-local. The default object store can be non-durable `memory`; do not use
it in production (`crates/queryfabric-demo/src/main.rs`).

Active-active replicas can serve the demo's read/query surface, but operators
should not promise durable, cross-replica-consistent provenance or audit
behavior. Broader multi-instance durability is not implemented and currently
has no assigned implementation phase (proposed under `ROADMAP.md` WP2).

### Topology 3: federated multi-node deployment with one hub

The federation substrate supports one hub actor and multiple cluster node
actors, with registration, resource announcements, health probing, endpoint
discovery, and schema-sync broadcasts
(`crates/queryfabric-federation/src/lib.rs`,
`crates/queryfabric-federation/src/hub_actor.rs`,
`crates/queryfabric-federation/src/node_actor.rs`,
`crates/queryfabric-federation/src/transport.rs`,
`crates/queryfabric-federation/tests/federation_two_node.rs`).

The health monitor marks a failing cluster `Unreachable` and delegated
routing stops using it. The hub can still route to other healthy clusters as
long as its process stays up
(`crates/queryfabric-cluster/src/health_monitor.rs`,
`crates/queryfabric-cluster/src/health.rs`,
`crates/queryfabric-cluster/src/routing.rs`).

This is **single-hub, best-effort resilience**, not hub failover.

## What works today

### Health monitoring and degraded routing

The generic `HealthMonitorActor` periodically probes every registered
cluster, caches its last result, and uses a circuit breaker:
three consecutive failures open the circuit for a 30-second cooldown by
default (`crates/queryfabric-cluster/src/health_monitor.rs`).

- `Healthy` and `Degraded` are delegatable;
- `Unknown` and `Unreachable` are not
  (`crates/queryfabric-cluster/src/health.rs`).

After a successful health ping, the transport-backed probe tries to refresh
the cached Flight endpoint (`crates/queryfabric-federation/src/transport.rs`).

### Resource registry and locality index

The hub maintains:

- a `cluster_refs` map keyed by cluster id;
- a `resource_index` map keyed by resource id
  (`crates/queryfabric-cluster/src/registry.rs`).

Cluster registration inserts or replaces a cluster handle; resource
announcements insert, replace, or remove locality entries
(`crates/queryfabric-federation/src/hub_actor.rs`).

Routing then groups requested resources by remote cluster and treats unknown
resources as local (`crates/queryfabric-cluster/src/routing.rs`).

The index is **in-memory and last-writer-wins**, with no persistent event
log, lease, epoch, or conflict resolver.

### Restart behavior under systemd

The module sets `Restart=on-failure` with a short delay and injects secrets
through `LoadCredential` at each start (`nix/modules/queryfabric.nix`).
Expect quick recovery from a process crash, not durable shared state or
preserved semantics across replicas.

## Single points of failure today

### The hub is a current single point of failure

One hub actor handles registration and resource announcements. Its shared
registry (`HubRegistryState`) uses in-memory `papaya` maps, not persisted
storage
(`crates/queryfabric-federation/src/hub_actor.rs`,
`crates/queryfabric-cluster/src/registry.rs`).

If the hub process dies:

- new `RegisterCluster` calls fail;
- previously announced locality is lost unless hosts add their own
  persistence;
- schema-sync broadcast coordination is lost.

### The demo still has process-local state

The demo keeps provenance and ownership in memory
(`crates/queryfabric-demo/src/main.rs`,
`crates/queryfabric-demo/src/http.rs`), so multi-instance deployment cannot
yet promise consistent audit history or shared authorization metadata.

### NAT traversal is not implemented

The swarm bootstrap code accepts explicit listen addresses, optional
bootstrap multiaddrs, and optional mDNS for local discovery
(`crates/queryfabric-cluster/src/swarm.rs`). Without NAT traversal, operators
should assume reachable, operator-managed addresses.

## Federation message failure analysis

See `crates/queryfabric-federation/src/lib.rs` for the wire-visible message set.

### `RegisterCluster`

The hub validates registration through the host's `register_cluster` hook,
then inserts a cluster handle with no Flight endpoint yet and returns schema
facts plus an assigned `cluster_id`
(`crates/queryfabric-federation/src/hub_actor.rs`,
`crates/queryfabric-federation/src/host.rs`).

On failure:

- if the hub is down, registration cannot complete;
- if the host rejects the password or identity, registration fails cleanly;
- if the hub later restarts, the in-memory registration state is gone and
  clusters must re-register.

### `HealthPing`

The node answers `HealthPing` from its own `storage_ok`, `resource_count`,
schema version, uptime, and host revision
(`crates/queryfabric-federation/src/node_actor.rs`).

On failure:

- a timed-out or failed probe becomes `Unreachable`;
- after repeated failures the circuit breaker suppresses further probes until
  cooldown expires;
- an unreachable node stops being eligible for delegated routing
  (`crates/queryfabric-cluster/src/health_monitor.rs`,
  `crates/queryfabric-cluster/src/health.rs`).

### `SchemaSync`

The hub can broadcast a `SchemaSync` to every registered cluster via the
local `SyncAllSchemas` admin message
(`crates/queryfabric-federation/src/hub_actor.rs`).

The node applies migrations as follows:

- migrations with versions at or below the current version are skipped;
- only `CREATE` and `ALTER` DDL bodies are accepted;
- pending migrations run in the order supplied;
- execution stops at the first rejection or failure
  (`crates/queryfabric-federation/src/schema.rs`).

The node cannot detect different migrations with the same version. The
numeric `version <= applied_version` check is its only protection against
out-of-order lists. No hub failover mechanism coordinates competing
schema-sync senders.

### `ResourceAnnouncement`

`Added` and `Updated` both call `upsert_resource`; `Removed` deletes the
resource entry; host side effects run only as a best-effort hook
(`crates/queryfabric-federation/src/hub_actor.rs`).

An unavailable hub loses the announcement unless the host retries. If two
nodes announce the same `resource_id`, the last processed announcement wins.
The registry has no merge, quorum, lease, or tombstone ordering mechanism.

### `CatalogRequest`

The node can answer a `CatalogRequest` by returning `host.catalog(since)`
with an `as_of` timestamp
(`crates/queryfabric-federation/src/node_actor.rs`).

The caller sees transport errors as request failures. The hub skeleton does
not issue `CatalogRequest`, so the current repository has no built-in retry,
reconciliation, or persistence path for it.

### `GetFlightEndpoint`

The node returns its configured Flight endpoint and TLS bit
(`crates/queryfabric-federation/src/node_actor.rs`).

Endpoint refresh is opportunistic: if `GetFlightEndpoint` fails, a successful
`HealthPing` can leave the cached endpoint unchanged
(`crates/queryfabric-federation/src/transport.rs`). A healthy cluster still
needs a cached endpoint for delegated Flight routing.

## Planned WP2 work

The NGI Fediversity WP2 grant application proposes the work below. None of it
is implemented.

### Planned: hub failover

Two candidate designs are plausible from the current code structure:

1. **Standby hub plus re-registration.**
2. **DHT-based hub election with one active writer.**

**Standby hub plus re-registration** is the leading candidate:

- the protocol already has explicit `RegisterCluster` and
  `ResourceAnnouncement` flows that can be replayed after hub loss;
- the registry is in-memory and last-writer-wins, so a warm
  standby plus deterministic replay is a smaller change than introducing a
  consensus-style election protocol;
- this keeps the protocol operationally simple for NixOS-first deployments.

WP2 would persist enough registration and locality
state for a standby hub to take over, then require clusters to re-register
and re-announce on failover.

### Planned: NAT traversal

The current code assumes operator-managed reachability. WP2 would support
nodes behind NAT, likely through relay-assisted peer discovery and explicit
fallback behavior when peers cannot connect directly. The transport mechanism
is still undecided.

### Planned: schema-sync conflict handling

The current `SchemaSync` path lacks conflict detection. WP2 should add:

- a durable schema plan identifier or digest per migration set;
- rejection of divergent migrations reusing the same version number;
- replay-safe ordering rules across hub restart or failover.

These are design targets. Today the node uses the supplied order, accepts
only allowed DDL, and stops at the first rejection or failure.

## Operator guidance

### Safe promises today

- A single-node NixOS deployment is the supported operational baseline.
- systemd is configured to restart the service on failure on that node.
- Shared Postgres and S3 can externalize the demo's main data path and export
  artifacts.
- The federation substrate can monitor cluster health and avoid delegating to
  unreachable nodes when run with one hub and reachable nodes.

### Promises not yet safe

- Do not promise hub failover.
- Do not promise NAT-transparent federation across arbitrary networks.
- Do not promise conflict-free schema synchronization across independent hub
  writers.
- Do not describe the current demo as fully stateless or fully active-active:
  provenance and ownership are still process-local.

For deployment wiring, see [Self-hosting on NixOS](./self-hosting-nixos.md).
For sizing, see the separate resource-footprint chapter if your checkout
includes it. These availability details do not depend on it.
