# Plan: SynDB Generic Extractions And QueryFabric MVP

- **Status:** in-progress (MVP baseline delivered; post-MVP Phases 05–07 open)
- **Grant lens:** NGI Fediversity alignment (moved to the [applications checkout](https://codeberg.org/caniko/applications))
- **MVP gate:** end of Phase 04C
- **Historical plan:** SynDB `docs/src/planning/queryfabric-upstream/`

Keep this active plan out of `docs/src/SUMMARY.md`. Move durable guidance into
published chapters during Phase 07.

## North Star

Release QueryFabric as a trustworthy portable compiler. Prove that independently
configured, reproducibly deployed NixOS reference hosts can export, transfer,
validate, and import one tabular resource conforming to a published profile.
Extract only neutral components that preserve SynDB behavior.

Copying code is not extraction. Prove upstream behavior, downstream adoption,
duplicate removal, and release-tier disposition before calling it complete.

## Scope

### Compiler baseline

- stable parse → bind → analyze → emit facade for SQL and SyQL;
- immutable catalog snapshots and typed parameters;
- safe PostgreSQL and ClickHouse emission;
- structured result schema, provenance, capabilities, and diagnostics;
- PostgreSQL reference-host execution with prepared values, read-only
  credentials, limits, and cancellation;
- honest crate/package/release automation;
- one canonical QueryFabric revision consumed by SynDB; and
- upstream and downstream reproducibility gates.

The compiler baseline is necessary but not a strong Fediversity outcome on its
own. The grant-facing proof is host-to-host tabular resource portability.

### Host-to-host tabular resource-portability MVP

- legacy/export-only bundle 1.0 plus import-ready bundle 2.0 using RFC 8785,
  typed BLAKE3-256 digests, one normative tabular CSV import profile, and public
  cross-language conformance fixtures;
- a transport-neutral validator and import planner that carries citations,
  licence/restriction, and origin-attributed source provenance without treating
  source actors as target authorization;
- authenticated, operator-mediated export -> transfer -> dry-run -> import
  between two hosts with separate PostgreSQL databases, object-store buckets,
  credentials, state directories, and catalog identities;
- bundle and artifact integrity checks, bounded parsing, explicit trust policy,
  predeclared relation/resource mapping, conflict diagnostics, idempotency, and
  atomic visibility of a successful import;
- persistent import receipts, imported rows, carried source evidence, locally
  assigned policy/owner, target import event, and mapping that survive a
  target-host restart;
- a reproducible NixOS migration test, current operator documentation,
  accessibility/security evidence, clean two-run footprint evidence, honest
  governance, and an upstream-ready module handoff; and
- a public, objectively verifiable FLOS release handoff. A reachable tag or
  publication still requires explicit maintainer action.

### Post-MVP extensions

Phases 05–07 track Flight, isolated execution, and backlog disposition. The
other extensions below describe possible scope, not additional open phases.

- full generic Arrow Flight service/client contract;
- isolated Kubernetes runtime and one-shot worker;
- production federation transport and data-plane integration;
- production high availability, provider failover, NAT traversal, and adaptive
  placement;
- a second embedded backend such as SQLite or DataFusion;
- broad generic CLI/test orchestration; and
- optional utility extractions that lack a second consumer or parity tests.

### Explicit non-goals

- moving SynDB's `ChQuery`, query host, dataset descriptors, database schemas,
  ETL/GPU/search/neuro code, or domain authorization into QueryFabric;
- treating the demonstrator's process-local stores as production persistence;
- claiming public packages, production federation, or isolated execution
  before their evidence exists;
- claiming full service migration, Fediverse interoperability, Fediversity
  adoption/conformance, easy non-expert self-hosting, low resource use, or
  WCAG conformance before the corresponding proof exists;
- claiming GDPR/legal compliance from narrowly tested access, export, or erase
  mechanisms; and
- publishing incomplete crates merely because Cargo metadata currently permits
  it.

## MVP Architecture

| Boundary | QueryFabric owns | Host owns |
|---|---|---|
| input | dialect, query text, typed parameter schema/values, catalog trait | identity, authorization, catalog construction, requested backend policy |
| compilation | parse, bind, normalize, capability analysis, result schema, provenance, safe emission | backend choice and policy-specific rejection |
| execution | typed artifact contract and cancellation-aware runtime traits | credentials, prepared execution, connection pooling, row/time/size budgets |
| response | schema, provenance, diagnostics, backend artifact metadata | rows/stream transport, redaction, audit persistence |
| portability | bundle/profile schema, canonicalization, bounded validation, integrity facts, neutral import plan/report | authentication, trusted hash/signature source, artifact transport, URI allowlist, predeclared-target mapping, transactional apply, durable receipt/state |
| operations | compiler/package conformance and reference fixtures | deployment, queueing, durable state, federation, worker lifecycle |

Keep the stable library surface aligned with `DECISIONS.md` D003/D004. The demo
is an acceptance host; host policy stays out of the facade. Its NixOS test
checks provider-oriented deployability and tabular-resource-migration
conformance. It proves neither adoption by two real providers nor universal
self-hosting.

## Extraction Graduation Contract

Every extraction phase must pass all these gates before it closes:

- [ ] A neutral contract is backed by a second consumer or the public compiler
      facade.
- [ ] Original source tests are ported before source behavior is removed.
- [ ] QueryFabric implementation code is free of SynDB domain names, defaults,
      environment variables, images, and resources.
- [ ] Default and all-feature focused tests pass upstream.
- [ ] SynDB consumes the canonical upstream revision and focused downstream
      tests pass.
- [ ] Duplicate source is deleted in the same phase; only thin domain adapters
      or re-exports remain.
- [ ] Security, timeout, and lifecycle arguments are honored; no publishable API
      is an unconditional stub.
- [ ] The crate is assigned to stable, registry-unpublished/experimental, or
      rejected release tier.

Audit commands (replace the placeholder with the SynDB checkout):

```bash
rg -n 'syndb|SyndbTable|neurometa|GraphTrainingSet|SYNDB_' crates
rg -n 'struct DynamicClient|enum ChType|struct ClickHouseConfig' \
  '<SYNDB_REPO>/crates'
```

Matches in docs, migration shims, or explicit fixtures need a written
justification. Matches in reusable implementation code fail the gate.

## Phase Map

Phases 00–04C are retired as active execution plans (pre-retirement plan text
is preserved in Git history at commit `40a2782`). Their dependency sequence
was: `01` and `02` independently depended on `00`; `03` depended on `00, 01,
02`; `04A` depended on `01, 02, 03`; `04B` depended on `04A`; and `04C`
depended on `04B`. [ROADMAP.md](../../../ROADMAP.md) and
[docs/src/project/evidence.md](../../src/project/evidence.md) distinguish the
implemented repository migration proof from remaining 04C release-readiness
gates (manual accessibility review, two-run clean footprint, public
crates.io/site release, upstream nixpkgs handoff, and extracting
`queryfabric-runtime`'s optional `flight` feature before publishing).

| Open phase | Outcome | Depends on |
|---|---|---|
| [05](05-flight-contract-graduation.md) | Generic Flight service/client reaches parity before SynDB migration | 04C (MVP release gate) |
| [06](06-isolated-execution-extension.md) | Self-contained worker/K8s protocol, artifact, and Kind proof | 05 |
| [07](07-backlog-disposition-and-plan-retirement.md) | Adopt or remove optional copies; retire stale plans | 04C (MVP release gate); can overlap 05/06 |

## Execution Waves

Waves 0–3C record the retired MVP sequence. Waves 4–5 cover the open work.

| Wave | Phases | Coordination |
|---|---|---|
| 0 | 00 | no code migration until inputs and lineage are valid |
| 1 | 01, 02 | SynDB Flight safety and compiler hardening use separate worktrees |
| 2 | 03 | DynamicClient convergence consumes Phase 02's identifier contract |
| 3A | 04A | freeze the import-ready format/profile and neutral validation artifacts |
| 3B | 04B | implement host apply/persistence only after 04A fixtures pass |
| 3C | 04C | integrate the independent-host/release proof only after 04B failure/role gates pass |
| 4 | 05 and the audit portion of 07 | post-MVP; Flight and backlog analysis can proceed independently |
| 5 | 06 and remaining 07 cleanup | isolated execution depends on the graduated Flight protocol |

## Stable Release Tier

The proposed 0.2 Rust dependency closure is:

1. `queryfabric-contract`
2. `queryfabric-ir`
3. `queryfabric-catalog`
4. `queryfabric-dialect-sql`
5. `queryfabric-dialect-syql`
6. `queryfabric-runtime`, limited to honest contracts and with pre-graduation
   Flight moved out of its published feature surface (still open at `0.2.0`:
   `crates/queryfabric-runtime/Cargo.toml` still defines the optional `flight`
   feature, so extraction into registry-unpublished `queryfabric-flight` in
   Phase 05 remains a prerequisite before publishing `queryfabric-runtime`)
7. `queryfabric-adapter-postgres`
8. `queryfabric-adapter-clickhouse`
9. `queryfabric-opt`
10. `queryfabric`

At `0.2.0`, Cargo metadata already marks these nine crates `publish = false`;
keep them registry-unpublished until a later graduation phase proves them:
`queryfabric-changelog`,
`queryfabric-cli-toolbelt`, `queryfabric-cmd-runner`,
`queryfabric-release`, `queryfabric-runtime-k8s`,
`queryfabric-seaorm-ext`, `queryfabric-test-rig`,
`queryfabric-types`, and `queryfabric-worker`.

Keep the release tier generated/checked against Cargo metadata; do not maintain
separate lists in scripts and docs. `queryfabric-portability` and its support
crates may stay registry-unpublished for 0.2. Their bundle schema, fixtures,
source, and tests are public FLOS deliverables. `publish = false` means neither
closed-source nor private.

## Grant Milestone Overlay

This engineering plan is neither proposal prose nor a budget. It implies no
owner, effort, rate, amount, adopter, or upstream commitment. The retired
phases below record grant treatment, not open work.

| Plan work | Grant treatment | Public verification |
|---|---|---|
| Phase 00 | prerequisite/compliance; not a standalone R&D claim | reproducible root gates and one canonical lineage |
| Phase 01 | downstream regression repair; exclude from proposed funded milestones by default | SynDB production-path tests |
| Phase 02 | compiler/security baseline; fund only genuinely new, scoped R&D | adversarial compiler and release-tier evidence |
| Phase 03 | extraction convergence/maintenance; exclude by default | duplicate removal and downstream adoption |
| Phase 04A | primary portability-format R&D outcome | schema/profile, fixtures, validator/import tests, threat-model evidence |
| Phase 04B | primary host-application R&D outcome | dry-run/apply, target mapping, durable state, role separation, replay/failure evidence |
| Phase 04C | primary deployability and impact proof | independent NixOS export-transfer-import test, restart proof, docs/accessibility/footprint evidence, release handoff |
| Phases 05-06 | post-MVP extensions outside the default application scope | their own later RFCs and black-box gates |
| Phase 07 | post-MVP disposition and plan retirement | fresh progress audit and evidence-preserving cleanup |

For each proposal milestone drawn from this table, the applicant must supply
effort, rate, schedule, dependencies, risks, and a public result location.

## Whole-Plan Guardrails

- Work from a new branch based on canonical QueryFabric `trunk`. The vendored
  topic branch is evidence, not a merge base.
- Do not delete source behavior until its upstream tests pass and SynDB has
  switched consumers.
- Fix the dev shell rather than using `/tmp` Cargo isolation as the final gate.
- Do not bypass failed pure Nix evaluation when claiming SynDB compatibility.
- Do not convert ignored tests into release evidence.
- Do not invent worker images, charts, grant facts, package releases, or
  registry state.
- Content hashes are not signatures. Until a signature design exists, require
  an authenticated operator and an expected hash from a trusted channel.
- Do not fetch bundle-provided URIs or JSON-LD contexts automatically. The host
  must apply an explicit scheme/domain/path policy and bounded transfer.
- Do not use AI-assisted planning text in an application unless the applicant
  has preserved the disclosure and prompt/output record required by NLnet.
- Stop a phase when a required source artifact is missing and record the exact
  producer, regeneration workflow, and proof command (matching the pre-retirement
  discovery dossier at commit `40a2782` where applicable, without inventing
  replacements).
- Passing the local release-candidate gate does not publish, tag, push, or
  deploy; each remains a separate, explicit operator decision.

## Whole-Plan Acceptance

Before calling the MVP complete (the repository migration proof is implemented;
remaining unchecked items are tracked in [ROADMAP.md](../../../ROADMAP.md),
[docs/src/project/evidence.md](../../src/project/evidence.md), and Phase 05 for
`queryfabric-runtime`'s optional `flight` feature):

- [ ] QueryFabric's normal repo-root build, Clippy, test, `nix flake check`,
      REUSE, docs, default/all-feature, MSRV, and package gates pass.
- [ ] the canonical applications checkout's grant packet has producer-supplied
      copyright and SPDX metadata before submission; it remains outside the
      QueryFabric release tree rather than being silently relicensed.
- [ ] adversarial tests cover identifiers and every other catalog-derived
      emitted token, and CTE error-propagation tests pass for PostgreSQL and
      ClickHouse.
- [x] the demo executes a parameterized query and returns result schema,
      provenance, diagnostics, and catalog snapshot identity.
- [ ] the demo rejects unauthorized/malformed/over-budget requests and executes
      through a read-only database role with cancellation.
- [x] the existing NixOS self-host VM test covers the new query contract and
      relevant rejection cases, and a separate multi-node migration check
      isolates alpha, beta, and transfer credentials.
- [x] alpha exports a profile-conforming tabular bundle and artifact, an
      operator transfers them without sharing alpha's database/bucket
      credentials, and an initially empty beta dry-runs and imports them.
- [x] beta returns the imported rows plus origin-attributed source evidence,
      local policy/owner and target import event, persists the mapping/receipt,
      survives restart, and treats replay idempotently.
- [ ] apply re-authorizes and binds the plan to the current target revision and
      immutable staged objects, then revalidates bytes/schema/row count before
      commit.
- [ ] schema-admin, read-only query, and narrow import-writer principals are
      distinct, and the query path cannot reach the writer.
- [ ] tampered/unsupported/oversized bundles and artifacts, forbidden URIs,
      conflicts, unauthorized imports, and injected mid-apply failure leave no
      partially visible resource.
- [ ] accessibility automation and a scoped manual review are published without
      claiming unproven WCAG conformance.
- [ ] offline-capable Nix audit/deny checks use a flake-locked RustSec database
      and are the same checks CI executes.
- [x] documentation examples either compile in a real test target or are
      explicitly classified as non-Rust/illustrative; the portability chapter
      uses only implemented APIs.
- [ ] release footprint evidence is measured twice from the clean candidate
      under a tolerance declared before measurement.
- [ ] governance names only real maintainers and records the actual decision,
      release, security, and continuity process without inventing a team.
- [ ] the NixOS package/module has an upstream-style self-contained test,
      generated option docs, and a reviewable patch/handoff; no public
      upstream/adoption claim precedes an authorized real issue/PR or merge.
- [ ] SynDB's submodule and flake input resolve to the same reachable canonical
      QueryFabric commit.
- [ ] SynDB focused tests plus workspace build, Clippy, and test pass under its
      repaired Nix/UV environment.
- [ ] only the ten stable compiler crates are packageable/publishable.
- [ ] no publish workflow targets a registry-unpublished crate, and no stable
      crate exposes the unfinished Flight feature.
- [ ] exact-SemVer release automation has one source of truth and no guaranteed
      failing artifact job.
- [ ] documentation accurately distinguishes compiler, demonstrator,
      experimental Flight, isolated execution, federation, and unpublished
      packages.
- [ ] proposal-facing material distinguishes the bounded tabular-resource
      migration proof from arbitrary resources, dynamic schema creation, full
      service migration, or HA and contains no unresolved link to a missing
      grant plan.

## Plan Completion And Retirement

Audit progress in both repositories during Phase 07 before removing the old
SynDB `queryfabric-upstream` plan or condensing it into durable
architecture/migration docs. Carry unresolved work forward explicitly; do not
drop unchecked files just because this plan replaces them.
