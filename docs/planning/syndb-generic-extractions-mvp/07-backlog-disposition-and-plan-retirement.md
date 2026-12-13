# Phase 07: Backlog Disposition And Plan Retirement

## Goal

Resolve unproven utility copies and correct durable project evidence. Audit
the implementation before retiring obsolete plans. Copying alone justifies
neither keeping nor publishing a crate.

## Backlog Matrix

| Item | Default disposition | Graduation evidence |
|---|---|---|
| `queryfabric-types` | registry-unpublished; compare with SynDB `shared` and remove unused duplicate | second consumer, full type/conversion/schema parity, SynDB adoption |
| `queryfabric-seaorm-ext` | retain neutral connection/vector helpers registry-unpublished; defer active-enum macro | SeaORM version compatibility, moved macro tests, two consumers |
| `queryfabric-changelog` | registry-unpublished or remove incomplete copy | injectable fetching/config, original SynDB extraction/report tests, real consumer |
| `queryfabric-cli-toolbelt` | registry-unpublished until every public module is behaviorally correct | real Flight auth/timeouts, correct `500m` quantity handling, Docker helper stdin protocol, tests |
| `queryfabric-test-rig` | keep generic Docker/process primitives registry-unpublished; leave service stacks in SynDB | parameterized names/networks, no SynDB defaults, portable service fixture |
| `queryfabric-cmd-runner` | registry-unpublished unless used outside release/dev tooling | stable command/error contract and second consumer |
| `queryfabric-paseto` typed profile | generalize or move host profile back to SynDB | versioned neutral resource scope; no dataset/table fields |
| `queryfabric-release` and legacy script | one internal producer, not a public library | simit-compatible exact-SemVer workflow and generated metadata |
| `queryfabric-flight` | registry-unpublished through Phase 05 | server/client parity, real auth/metadata/stream tests, SynDB adoption |
| duplicate `spawn_traced` and Arrow wrappers | consolidate if semantics are identical | focused tests and no loss of domain error context |
| ClickHouse wrapper alias `_syndb_arrow_safe` in `crates/queryfabric-adapter-clickhouse/src/arrow.rs` | replace with a neutral, collision-resistant alias | focused tests preserve Arrow wrapping behavior |
| federation substrate | remain registry-unpublished/experimental | separate RFC and production transport/data-plane/persistence proof |

For each row, choose one:

1. **graduate** — satisfy the extraction contract, adopt in SynDB, remove the
   duplicate, and reconsider publication;
2. **keep registry-unpublished** — useful public-source internal code with
   honest experimental docs;
3. **move back** — QueryFabric copy lacks a neutral consumer or behavior; or
4. **delete** — dead/unconsumed copy with source history preserved by Git.

## Durable Documentation Work

### Verify pre-MVP evidence rather than creating it late

Pre-MVP work owns the first repair of broken grant-plan links plus
portability/security claims, accessibility evidence, documentation examples,
and two-run footprint evidence for MVP reviewers; do not defer those gates to
post-MVP cleanup.

This phase rechecks those pre-MVP repairs and durable evidence across
[ROADMAP.md](../../../ROADMAP.md), [reviewer evidence](../../src/project/evidence.md),
the [threat model](../../src/project/threat-model.md), compatibility, migration,
changelog, accessibility findings, and the footprint report against the
implemented release. Correct any regressions or drifted evidence before
retirement. Do not invent applicant facts or silently copy an old claim map
to preserve a historical link.

## Plan Retirement Workflow

Run a fresh read-only audit of:

- this plan;
- SynDB `docs/src/planning/queryfabric-upstream/`;
- any vendored QueryFabric planning/grant directories; and
- repository state, tests, CI, package registries, and deployed demo evidence.

For every old task, record:

- implemented and still tested;
- superseded by a named phase/durable document;
- intentionally rejected with rationale;
- deferred with an owner/entry criterion; or
- blocked under a complete missing-artifact contract.

Move durable architecture, operations, migration, and security guidance into
stable docs. Remove planning-only pages from navigation and delete old plans
only if neither unresolved work nor unique evidence will be lost.

## Deliverables

- explicit disposition for every copied/optional crate and old-plan item;
- adopted implementations or deleted/registry-unpublished copies, with tests;
- current canonical roadmap, reviewer evidence, and threat model links and
  verified public evidence;
- honest final roadmap/threat/release status; and
- retirement audit and cleanup of obsolete planning files.

## Acceptance

- [ ] Cargo metadata and documentation agree on workspace and publish tiers.
- [ ] No registry-published crate contains ignored security/timeout inputs,
      zero-test copied behavior, or guaranteed `NotImplemented` primary paths.
- [ ] Every deleted SynDB implementation has an adopted upstream replacement
      and moved behavior tests.
- [ ] Every retained domain implementation has a written boundary rationale.
- [ ] No canonical page links to an absent application plan or resurrects stale
      applicant/budget/release facts.
- [ ] Documentation builds and link checks pass:

  ```bash
  nix develop -c mdbook build docs
  nix develop -c plinth-project check --config website/plinth-project.toml
  ```

- [ ] Current two-run footprint and accessibility/security/documentation
      evidence names the released revision.
- [ ] The plan-progress report shows that retirement lost no unresolved tasks.
- [ ] Old planning pages are absent from published navigation.
- [ ] Both repositories pass their full gates after final cleanup.

## Non-Goals

- forcing every generic utility into QueryFabric;
- publishing internal developer tooling;
- retaining grant-application planning forever;
- delaying reviewer-facing accessibility, security, documentation, grant-link,
  or footprint evidence until this post-MVP phase;
- declaring production federation without its own implementation plan; or
- deleting historical evidence before durable guidance is mapped.

## Stop Conditions

Stop retirement if an old plan is the only source for an unresolved
requirement, acceptance test, operational procedure, security decision, or
applicant-owned fact. Identify the durable destination and responsible producer
before removing that page.
