# QueryFabric vision

QueryFabric is a portability boundary for self-hosted analytical services: a
portable SQL/SyQL compiler plus the evidence machinery to move data between
independently configured hosts without losing meaning or provenance. Its
reference proof is deliberately narrow — export, transfer, validate, dry-run
and import one published tabular profile between two independent NixOS hosts,
reject tampered artifacts, and keep durable receipts. The intended users are
operators and platform engineers who need a bounded, testable migration path,
scientific-platform developers who need to parse and emit queries across
backends, and Python users who want server-side SQL or SyQL validation.

## Problem

Self-hosted analytical stacks become single-host silos. Moving a dataset
between them means ad-hoc dumps, unclear schema assumptions, and no way to show
afterwards that the data arrived intact. QueryFabric treats that as a compiler
and contract problem: parse the query language once, bind it against an
explicit catalog, compute which capabilities a query needs, and emit backend
SQL with reproducibility metadata and provenance records. Around the compiler
it adds the lifecycle pieces a migration needs — content-addressed bundles,
access/erasure traits, tenancy, federation messaging and a NixOS module.

## Principles

These are recorded in `DECISIONS.md`, `COMPATIBILITY.md` and `GOVERNANCE.md`.

- **One neutral core, hosts own policy.** No workspace crate names a host
  domain concept. The host injects provenance, access decisions, statistics and
  cluster health only by implementing the `queryfabric-contract` traits.
- **Execution stays outside.** QueryFabric emits SQL or a logical plan; it does
  not execute queries, manage auth, route, or orchestrate jobs. Build-time
  adapter hints live in `ExecutionHints`, not in relational semantics.
- **The facade is the API.** Internals are modular but the compatibility
  promise belongs to the `queryfabric` crate; parser-internal dependencies such
  as `sqlparser` are not part of it.
- **Claims are gated by reproducible evidence.** `docs/src/project/evidence.md`
  separates implemented proof from release, deployment, research and adoption
  claims, and the project states plainly that it is pre-release with no
  published crate or tag.
- **Capabilities are data.** Backend support is declared through
  `BackendAdapter::capabilities()`, a builtin capability manifest and a
  conformance JSON, so portability is a checked subset rather than an
  aspiration.
- **Compatibility changes are documented.** Breaking changes to the facade need
  a migration note and changelog entry; diagnostics codes and provenance field
  names stay stable once published.

## Scope

In scope: parsing SQL and downstream dialects such as SyQL into `ParsedQuery`;
binding against a catalog into `BoundQuery`; capability analysis and structured
diagnostics; emission for the verified portable subset with provenance
receipts; ClickHouse and PostgreSQL adapters; DataFusion/Flight runtime pieces;
Arrow Flight job queue, clustering and federation; portability bundles, access
and tenancy crates; a Python binding; web, Leptos and Dioxus front ends; the
CLI toolbelt; a hardened NixOS module with an end-to-end VM test.

## Non-goals

- Host routing and fan-out, auth, job orchestration, host-specific ontology and
  metadata resolution, and backend execution itself are explicitly out of core.
- The importer accepts one artifact against an exactly matching target schema;
  multi-resource migration sets, column mapping and safe typed conversion are
  future research.
- The NixOS module does not provision PostgreSQL, S3, DNS, TLS or an identity
  provider, and no OCI image is published.
- No WCAG conformance level is claimed: the structural accessibility check is
  automated, manual review is not done.

## Direction

The unreleased changelog is dominated by packaging and release plumbing:
`queryfabric-release`, PyPI publishing and release orchestration workflows,
mdBook narrative pages, and new supporting crates (runtime-k8s, seaorm-ext,
types, worker, changelog). Backend work is attaching ClickHouse database
selection to every select endpoint and keeping Arrow/OpenDAL dependencies
current. CI moved to self-hosted atlas runners with Nix tooling and audit/deny
gates. The public-release gate in the evidence page — a green full flake check,
two clean footprint runs, a published manual accessibility review, signed tag
and crates, and the combined site — is the next milestone rather than a shipped
state.

## Place in the fleet

Canix treats QueryFabric as a maintained project rather than a deployed
service: it appears in atlas maintenance and as a Simit updater target,
currently disabled in atlas fleet policy pending migration from its Crow
workflows, and it provides its own NixOS module for hosts that choose to run it.
