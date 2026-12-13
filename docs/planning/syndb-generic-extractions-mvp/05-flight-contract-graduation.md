# Phase 05: Flight Contract Graduation

## Goal

Extend QueryFabric's Arrow Flight frame to cover SynDB's current behavior.
Prove parity independently before migrating SynDB off its direct service.

Start after the host-to-host tabular resource-portability MVP (Gate 04C). Keep
Phase 01's direct production service in place throughout development. Verified
status correction against the current repository (`crates/queryfabric-runtime/Cargo.toml`,
`crates/queryfabric-runtime/src/flight.rs`): `queryfabric-runtime` still
exposes the optional `flight` feature and no `queryfabric-flight` crate exists
yet. Extracting that skeleton into a dedicated, registry-unpublished
`queryfabric-flight` crate remains an open release prerequisite before
publishing `queryfabric-runtime`. Extend the contract there and decide whether
to publish `queryfabric-flight` only after parity.

This phase is outside the default Fediversity application scope. SynDB's
existing Flight use does not justify displacing portable-import or
independent-host evidence.

## Starting Gaps

`FlightHandlers` and `FlightSkeleton` cannot represent:

- handler-provided response metadata/trailers;
- `get_schema`;
- `do_action` and `list_actions`;
- streamed Put results without first collecting a `Vec`;
- descriptor authorization before DoPut handling;
- SynDB's partial dataset allow/deny/citation/delegation metadata; or
- an explicit parity manifest for every supported RPC.

The CLI Flight builder ignores connect timeout and bearer token arguments and
supports only a narrow DoGet path.

## Contract Design

### Authentication and authorization order

Keep authentication as a host-supplied metadata-to-`Subject` trait. Separate:

1. ticket/descriptor decoding into generic target references;
2. coarse policy evaluation;
3. host data-plane authorization that may return partial access and opaque
   domain decision metadata; and
4. handler execution.

The generic layer owns ordering and gRPC status mapping. SynDB owns dataset
policy, descriptor meaning, citation values, and delegation errors.

### Handler responses

Each supported handler returns a structured response with:

- body or stream;
- initial response metadata;
- optional trailers/final status; and
- cancellation behavior.

DoGet stays streaming. DoPut streams `PutResult` values without collecting them.
Authorize uploads after decoding the first descriptor-bearing frame, before
passing payload batches to the host.

Add explicit handler seams for `get_schema`, `do_action`, and `list_actions`.
Keep RPCs that neither QueryFabric nor SynDB supports explicitly
`Unimplemented` and do not advertise them.

### Client builder

Replace the thin helper with a builder that applies:

- TLS mode and trust roots;
- connect timeout;
- per-request timeout;
- bearer metadata with secret-safe debug output;
- maximum encoding/decoding frame sizes; and
- generic opaque ticket/descriptor/action bytes.

Expose streaming DoGet, DoPut, and action operations required by the server
contract. Domain descriptor constructors remain in SynDB.

## Work

1. Convert Phase 01's RPC parity manifest into QueryFabric contract tests.
2. Extend traits without importing SynDB types or policy.
3. Add an in-process tonic server/client fixture covering every supported RPC,
   metadata, authorization stage, multi-batch streaming, cancellation, and
   errors.
4. Implement SynDB adapters over the new traits while production still uses
   the direct service.
5. Run the same black-box suite once against the direct service and once
   against the skeleton adapter. Compare status, metadata, schema, and batches.
6. Select the skeleton in production only after parity passes.
7. Remove the direct implementation only after a release cycle or an explicit
   rollback decision confirms the new path.

## Deliverables

- behavior-complete generic Flight traits and skeleton;
- Flight client builder that honors its configuration;
- QueryFabric-owned in-process end-to-end fixture;
- SynDB adapters with real access evaluation;
- black-box direct-versus-skeleton parity evidence; and
- controlled SynDB cutover with rollback path.

## Acceptance

- [ ] The builder honors every authentication, timeout, frame-limit, and TLS
      argument.
- [ ] DoGet and DoPut remain streaming under multi-batch load.
- [ ] Shutdown/cancellation drops the stream and backend work promptly.
- [ ] Descriptor/ticket authorization precedes delivery of protected data to
      any handler.
- [ ] Metadata/citations and partial-access information survive the generic
      frame without QueryFabric knowing their domain schema.
- [ ] QueryFabric tests pass:

  ```bash
  nix develop -c cargo test -p queryfabric-flight --all-features --locked
  nix develop -c cargo test -p queryfabric-cli-toolbelt --all-features --locked
  ```

- [ ] SynDB's non-ignored production-server suite from Phase 01 passes against
      the skeleton.
- [ ] `rg -n 'allow all' crates/services/flight/src` finds no production access
      evaluator.
- [ ] Keep the direct service in the commit that first selects the skeleton
      unless the parity/rollback evidence is independently reviewable.

## Non-Goals

- encoding SynDB dataset descriptors in QueryFabric;
- moving SynDB database/data-plane queries upstream;
- implementing every Arrow Flight RPC;
- coupling Flight to Kubernetes; or
- claiming federation from a Flight transport.

## Stop Conditions

If a behavior requires a SynDB domain type in QueryFabric, extend the opaque
metadata/adapter seam or keep the behavior in SynDB. If tonic/Arrow versions
prevent a shared streaming contract, record the exact version/API incompatibility
and its upstream producer before changing behavior or buffering entire streams.
