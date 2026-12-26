# Station agent interface descriptions

- **Status:** Proposed logical interface for AGENT-1; exact MCP revision, transport, authentication, and approval mechanism remain open.
- **Scope:** Station discovery, draft/validation, operator-approved station-state commit, and outcome lookup for one to five v1 channels. The roster model can grow beyond five after a product and capacity decision.
- **Authority:** All reads use the station query boundary and all mutations use the station write authority described in [Station plan foundation](station-plan-foundation.md). This interface does not expose Oob writes, QAM/plant control, media bytes, credentials, or an immediate Master Control take.

This note describes the logical resources, operations, inputs, results, and failure behavior. It is not a selected MCP wire schema and does not close protocol, deployment, identity, or approval-surface decisions. Implementations must preserve these semantics when those choices are made.

## Shared result conventions

Every read returns a state envelope:

| Field | Meaning |
| --- | --- |
| `state` | `present`, `absent`, or `unavailable`. An empty collection is `present` with an empty `items` array. `absent` is returned only when the authority successfully confirms there is no such record. |
| `queried_at_utc` | Time Downlink completed the query, in UTC. |
| `source_revisions` | Revisions of sources that contributed to the answer. Omit when the source could not be queried. |
| `source_observed_at_utc` | Observation time for each contributing source when available. |
| `freshness` | `current`, `stale`, or `unknown`, based on the source's documented freshness policy. |
| `reason` | Stable reason code for `absent` or `unavailable`, when applicable. Do not include secrets or raw backend errors. |

For a multi-source channel response, the top-level state says whether the channel resource itself was found. Each independently sourced section reports its own `present`, `absent`, or `unavailable` state, freshness, and source revisions; do not collapse inconsistent snapshots into one synthetic revision. A response must distinguish the current source revision vector from a plan's `validated_against` vector. Timestamps and revision identifiers use the authoritative service's canonical representation; their final wire types are a protocol-selection detail.

Every mutating request carries an authenticated actor context supplied by the selected transport/authorization design. A caller-supplied actor string is never sufficient authorization. Mutations include a unique request identity for safe retry and produce an audit record with actor, action, target, input revisions, outcome, and resulting revisions. Audit records omit request bodies, credentials, and protected media.

## Read resources

| Resource | Description and result |
| --- | --- |
| `station://channels` | The complete configured channel roster from station authority, including stable channel ID, display name, enabled state, and each channel's current configuration revision. The response includes `roster_revision`; it never infers a channel from an Oob lineup response. An empty configured station is a present roster with no entries. |
| `station://channels/{channel_id}/state` | A channel-scoped view assembled from authoritative sources: channel identity and independent branding/genre; committed schedule and bumper placements; interruption schedule; transcoding profile and available capability/readiness status; current plan summary; and available worker/as-run summary. Each section names its source revision and freshness. Optional sections whose authorities are not ready are marked unavailable or omitted according to the published capability contract, never synthesized from fixture values. A plan includes its own revision, `validated_against` vector, and derived `validation_status` (`current`, `stale`, or `unknown`). Worker acknowledgement is not an as-run event. |
| `station://library/items/{item_id}` | One library record with stable item ID, title and schedule metadata, content classification/parental metadata, duration, artwork references, library revision, and the separately sourced media-readiness evidence needed for scheduling. Returns metadata and references only; it does not return media or artwork bytes. |

Resource reads are read-only. Implementations enforce the client's read scope before resolving a resource and emit a minimal read audit event for both allowed and denied attempts. A resource URI for an unknown ID returns `absent`; inability to query a backing authority returns `unavailable`, not an empty record.

## Operations

### `list_channels`

Optional tool equivalent of reading `station://channels`, for clients that cannot conveniently browse resources. It accepts an optional page size and opaque continuation token, and returns one roster page, the shared `roster_revision`, and an optional next token. Tokens are bound to that revision; if the roster changes between pages, the tool returns `stale_revision` and the client restarts enumeration. V1 has at most five channels, but this bounded-page contract supports a later approved cap increase. It has no selection filter that can silently hide configured channels and grants no write capability.

### `create_change_draft`

Creates a non-mutating draft for one channel or an explicitly named set of channels.

**Input:** one or more typed channel changes; the exact sorted target channel set; and a base revision vector for each affected channel plus any shared library/readiness sources used. Supported change kinds are channel profile (branding/genre and transcode profile), schedule entries and bumper placement, and interruption schedule. Each change identifies stable item/program references and explicit schedule time/duration fields; titles are never join keys. The request cannot change station-wide authority, Oob state, worker runtime state, or take-to-air state.

**Result:** draft ID, creation time, expiry or reconciliation policy, normalized proposed changes, exact target set and base revisions, and per-channel initial validation status. It does not change committed state or deliver a worker plan. Draft contents are immutable; an edit creates a new draft.

### `validate_change_draft`

Validates a draft against current authoritative state without committing it.

**Input:** draft ID. If a source revision has changed since the draft was created, validation returns `stale`; the caller must create a new draft from current state. A changed draft or base revision never silently inherits an earlier validation or approval.

**Result:** validation ID and digest bound to the exact draft contents, channel set, and current source revision vector; per-channel findings with stable codes and affected resource/item IDs; and an overall `valid`, `invalid`, or `stale` result. Findings distinguish missing or unready media, invalid fallback, unsupported profile, schedule conflict, malformed change, and stale source revision. An explicitly multi-channel draft is valid only when every member passes. Validation has no station-state or worker side effect.

### `commit_approved_change`

Submits an unchanged, valid draft for station-authority commit. The operator approval mechanism is not selected yet, but it must provide an unforgeable approval reference that Downlink verifies against the actor, exact draft digest, resource set, channel set, and base revision vector. The agent cannot approve its own draft.

**Input:** draft ID, validation ID/digest, approval reference, and idempotent request ID. The commit request repeats or cryptographically binds the exact channel set and base revisions from validation so Downlink can compare them at the write boundary.

**Result:** request/commit identity, overall station-state outcome, committed revision per channel when successful, and per-channel worker delivery state (`pending`, `acknowledged`, or `failed`) with an outcome lookup reference. Worker delivery occurs after the station-state transaction and does not roll back the committed station state. A separately requested single-channel commit is independent. An explicitly multi-channel commit is all-or-none at the station-state authority; worker acknowledgement can differ by channel after that commit. This operation never takes a channel to air.

Repeated use of the same request ID and identical request returns the original durable result. Reuse with different content is rejected. If the response is uncertain, clients use `get_change_outcome` and do not create a new request merely to retry.

### `get_change_outcome`

Reads the durable outcome for a request or commit identity without reapplying it.

**Result:** `not_found`, `pending`, or a completed/rejected outcome; per-channel committed revision, worker acknowledgement, and available as-run event references/timestamps. An as-run event is reported only when the Master Control authority recorded it. Schedule state, plan state, or worker acknowledgement alone must not be presented as proof that content was taken or completed.

## Error and audit behavior

Operations return stable error codes rather than backend text. At minimum, clients can distinguish `invalid_argument`, `not_found`, `unavailable`, `forbidden`, `stale_revision`, `validation_failed`, `approval_required`, `approval_invalid`, `approval_expired`, `conflict`, `idempotency_key_reused`, and `commit_pending`. Errors identify the affected channel/resource and current revision when policy permits. They do not disclose hidden resources, credential state, protected media, or internal service details.

Every resource read and `list_channels` attempt records an access audit event containing actor/client identity, request ID, timestamp, resource/capability, target IDs, outcome, and contributing source revisions/freshness when available. Draft, validation, approval, commit, and outcome lookup events are separately auditable. Drafts and validation results are attributable but do not count as committed station-state mutations. A rejected, unauthorized, stale, or invalid commit leaves committed station state unchanged. Audit retention, client identity binding, and operator approval presentation remain explicit AGENT-1 design decisions.

## Design holds and handoff

This interface closes the **logical description** of the initial MCP resources and station operations. It does not select supported MCP version, stdio versus remote transport, credential source, identity provider, client scopes, approval UI/provider, audit retention, or final JSON/schema representation. The architect must resolve those choices before AGENT-1 is marked design-complete for implementation. ST-1/ST-2, CH-1, MEDIA-1/2, TIME-1, MCR-1, TPL-1, and FEED-2 remain authoritative dependency sources for the fields and transaction guarantees described here.

Next handoff: `dl-architect` reconciles this logical contract with the chosen MCP revision and station authority; `dl-po` checks task wording and operator approval behavior; `dl-qa` derives independent client transcript and error-path cases; then `dl-dev-core` implements only after the listed source and transaction contracts are ready. This note does not pass G0, accept an ADR, or claim interoperability.
