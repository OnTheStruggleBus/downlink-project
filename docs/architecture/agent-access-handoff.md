# Model Context Protocol station access — architect handoff

- **Status:** Proposed boundary and PM handoff; protocol and authorization choices open
- **Reviewed:** Downlink `de4bb72352231e263020b29f3a70274215a27b59` (draft [PR #31](https://github.com/OnTheStruggleBus/downlink-project/pull/31)) plus the PO's [AGENT-1–4 stories](../roadmap.md); Oob accepted SD seam at `ff8bcfc348460ff82645f9113dacf54235e3aad6`
- **Governing:** [ADR-000](../ADR-000-bootstrap.md), [proposed ADR-001](../ADR-001-station-runtime.md), [station-side seam](seam-contract.md), and [channel-template handoff](channel-template-handoff.md). G0 remains open.
- **Protocol research:** [MCP 2026-07-28 overview](https://modelcontextprotocol.io/specification/2026-07-28), [tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools), and [HTTP authorization](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization), read 2026-12-11. This revision is a design input, not the selected Downlink implementation version.

## Proposed internal boundary

Model Context Protocol (MCP) is an agent-facing adapter to Downlink's station authority. The existing `dl-mcp` crate means **Master Control** and does not become the protocol server by name. Read resources and tools should project authoritative station state with revision and freshness; draft/validate tools should produce inspectable proposed changes; commit tools should invoke the same station validation and transaction path as operator actions. No adapter writes Oob's lineup, VCM, plant, or RF control plane. The feed worker consumes approved plans and never receives template edits or independent schedule-write authority. Final crate placement is open.

Discovery, draft, and commit must be separate capabilities. A draft is not on air. A commit must identify the actor, intended channel(s), base revision, validated draft, and request identity; the station authority must reject stale or unauthorized changes before mutation. Repeated requests and uncertain timeouts need a durable result lookup, so an agent can distinguish committed, rejected, and pending worker acknowledgement without repeating an on-air action. The audit record needs actor/client identity, action, target, input revision, outcome, resulting revision, and relevant acknowledgement. Tool descriptions, resources, and errors must not expose credentials, protected media, subscriber data, or secrets.

## Product goal and first increment

The agent track has one user outcome: an authorized station agent helps an operator understand and safely change independent channel state across a station of up to five channels. It discovers authoritative station state, prepares a revision-bound draft, explains per-channel validation results, submits only the specific change set the operator approved, and reports committed revisions and playout/as-run outcomes. All writes pass through Downlink's station authority and audit path; no operation writes Oob state.

Build this in distinct capability increments. **AGENT-2 is the first build candidate:** read-only discovery of one to five configured channels in version 1, with a roster-driven read contract that can scale beyond five, their independent branding/genre, schedules and bumpers, interruption schedules, transcoding profiles, schedule/library revisions, media readiness, and current plan/as-run state where available. Each response identifies its source revision and freshness, and discovery has no write or take capability. AGENT-3 adds draft and validation. AGENT-4 adds authorized commit and outcome observation only after station transaction, approval, and worker acknowledgement rules are decided. The agent may not silently promote a draft to committed or on-air state.

The track's completion evidence is an independent client walkthrough from discovery through an operator-approved change and later outcome lookup. It must demonstrate stale-revision rejection, denied actions, duplicate retry safety, and recovery from an uncertain response. These are product acceptance criteria, not permission to implement before the listed design holds are cleared.

**Read-audit proposal:** Downlink records every agent read attempt, including authorized requests and denials. A read event contains the resolvable actor/client identity, request ID and time, resource/capability, target channel/item IDs where applicable, outcome (`present`, `absent`, `unavailable`, or `denied`), and source revisions/freshness when available. It records no response body, protected media, or credentials. Sponsor/architect design still selects identity binding, retention, and access to audit records.

## PO workflow and acceptance proposal

**Status:** PO recommendation for sponsor disposition; identity, transport, and enforcement design remain with the architect.

1. The operator asks the agent to inspect a named channel or the configured channel roster. The agent reports the source revision, freshness, current plan/as-run state where available, and only media readiness facts needed for programming.
2. The operator requests a proposed schedule or template change. The agent creates a draft tied to the observed base revision and identifies every affected channel and asset.
3. Downlink validates the draft. The agent presents the proposed changes and validation results, including unready assets, invalid fallbacks, conflicts, and a stale base revision. A failed or stale draft cannot be committed.
4. The operator reviews and explicitly approves that specific validated draft, including its channel set and base revision. Any edit, changed validation result, or revision change requires review again.
5. Downlink's station authority rechecks authorization and the expected revision, then commits atomically and records the actor, approval, request identity, and outcome. A stale or denied request leaves committed station state and the worker plan unchanged. Duplicate retries return the original result.
6. The agent reports the committed revision and worker state as pending, acknowledged, or failed, then can look up the final result after a timeout or restart. It does not claim a take until Master Control/as-run evidence records one.

**Recommended approval boundary:** require operator approval for every station-state mutation; bind approval to the exact resources, channels, and per-channel base revisions. Do not allow the agent to approve its own draft. Treat an immediate on-air take as a separate Master Control action with its own authorization and confirmation. Sponsor disposition is needed before AGENT-3/4 build.

The initial agent product target is up to five channels. The access contract uses a roster-driven model that can scale beyond that limit after an explicit product and capacity decision. AGENT-2 must discover the full configured roster and per-channel state. AGENT-3/4 may draft and commit one or more channels with per-channel validation and revision vectors. An explicitly multi-channel batch is atomic under a station commit ID; a separately requested single-channel change remains independent. Worker acknowledgement remains per channel and may be partial after the station-state commit. Approval binds to the exact resource set, channel set, and revisions. The approval surface is an open AGENT-1 design decision: an MCP host/client UI may serve it, or a separate Downlink UI may be proposed for authorization. No Downlink Console implementation is authorized by this scope.

## Proposed AGENT-2 read surface

**Status:** Proposed architecture; implementation is held because the current workspace types are fixture values, not authoritative read models.

Candidate MCP resources are `station://channels` (configured station roster), `station://channels/{channel_id}/state` (that channel's current plan and available as-run summary), and `station://library/items/{item_id}` (metadata and readiness only). A `list_channels` tool may enumerate the same roster for clients that need a tool interface; it must not expose write, draft, commit, or take operations. No template resource is included until template identity/version and persistence are defined. The adapter reads through a station-owned query/service boundary; it does not read crate internals directly or call Oob write APIs.

Each resource result follows the envelope in [Station plan foundation](station-plan-foundation.md#read-result-and-freshness-semantics): `state`, `queried_at_utc`, optional `source_revisions` and `source_observed_at_utc`, `freshness`, and an optional reason code. Multi-source results report cross-source consistency separately. A combined current channel state must distinguish the current schedule/library revision vector from the plan's own `validated_against` vector and its derived `validation_status` (`current`, `stale`, or `unknown`). `absent` means the authority successfully answered and the requested channel/item/state does not exist; an empty collection is `present` with no entries. `unavailable` means the authority could not establish the answer; source revisions are omitted and clients must not interpret it as empty. Protected media bytes, artwork blobs, credentials, subscriber data, and Oob plant/control data are out of this read surface.

The detailed proposed read-model contract, ownership, revision vector, snapshot, and freshness rules are recorded in [Station plan foundation](station-plan-foundation.md#proposed-authoritative-read-models). The workspace currently has `Revision`, `StationRevisions`, local `ChannelId`/`ItemId`, and a four-state `MediaReadiness`; `PlayoutPlan` carries channel, plan revision, station revisions, item, and fallback; `StationPlayoutPlans` checks a supplied roster; `MasterControlEvent` has event kinds. They are provisional in-process values. There is no authoritative station query service, persisted configured-roster source, schedule/library record store, timestamp/freshness model, or durable/as-run query. In addition, `PlayoutPlan::new` accepts readiness as caller-supplied arguments and does not prove inspection/staging occurred. The AGENT-2 baseline therefore depends on ST-1/ST-2 for the authoritative roster and committed schedule/library reads, and MEDIA-1/2 for evidence-backed readiness. Plan/worker/as-run fields are optional capabilities that stay unavailable or unadvertised until MCR-1/FEED-2 establish their source and timestamps. Missing data must be returned as `unavailable`, never inferred from a constructed fixture.

AGENT-2 validation should use two independent MCP clients against a named Downlink revision and a controlled fixture containing a configured channel, schedule/library revisions, staged and non-staged items, plus absent and unavailable cases. QA records transcripts proving resource/tool discovery, read-only capability boundaries, revision/freshness fields, and the distinct empty/absent/unavailable results. Each transcript is paired with the corresponding read-audit event, proving actor/client, resource, target, outcome, and available source revision are logged without recording the response body. If the optional plan resource is enabled, its transcripts also cover `validation_status=current`, `stale`, and `unknown` without triggering a worker action. This is local client evidence; it does not prove a Downlink–Oob wire or Oob acceptance.

### PO and scrum re-review follow-up

`dl-po` and `dl-scrum` re-reviewed PR #47 at exact revision `e86a0310664e55feea5e24ccd26d848f23998194`.

| Review | Finding | Resolution/status |
| --- | --- | --- |
| `dl-po` | **Low:** The roadmap promised every agent operation uses the audit path, but AGENT-2 did not define or verify read auditing. | Define a minimal read event and add its transcript check to AGENT-2 acceptance in this revision. Retention and identity policy remain open. |
| `dl-scrum` | No findings; AGENT-2 holds and G0 status were consistent. | No changes required. Review covered planning flow and local docs, not the external issue board. |

`dl-po` re-reviewed the correction at exact revision `345a07ba8a9d3b3d124c21a782a34376eeb0b371` and found no remaining issues; the read-audit requirement is within the authorized read-only discovery scope.

## Decisions before implementation

1. **Sponsor:** Disposition the PO recommendation that an operator approves each specific schedule draft and that an immediate Master Control take needs separate approval. Confirm which initial clients may see station metadata and whether any later automated take is authorized. The protocol's [tools guidance](https://modelcontextprotocol.io/specification/2026-07-28/server/tools) describes model-invoked tools and recommends a user ability to deny invocations; Downlink must select its own enforceable policy.
2. **Architect and sponsor:** Select supported MCP revision(s), local versus remote transport, credential source, identity binding, capability scopes, and deployment boundary. The current [MCP authorization specification](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization) defines HTTP-based authorization and distinguishes stdio credentials; it does not choose Downlink's transport or identity provider. A remote HTTP design needs a field-level auth and failure contract before build.
3. **Architect with station owners:** ST-1, MEDIA-1, TPL-1, and CH-1 must define authoritative read models, template provenance, channel roster, revision checks, and readiness evidence. MCR-1 and FEED-2 must define the commit-to-worker acknowledgement boundary. Agent operations must use those same rules, including per-channel failures and restart reconciliation.
4. **Architect with Oob counterpart:** Internal MCP access does not change the accepted SD seam or add a fifth Downlink–Oob wire. If an agent-facing field is later published in library/listings or changes the program-feed binding, document and review a cross-repo seam amendment first. Oob's accepted SD design still lacks capture; HD and receiver policy remain proposed.

## PM card disposition

| Story | Proposed readiness | Main dependency or hold |
| --- | --- | --- |
| AGENT-1 — station agent access contract | PO workflow proposal ready; full access design in progress | Sponsor approval boundary and client access; architect protocol, identity, transport and enforcement design; ST-1, TPL-1, MCR-1 and FEED-2 interface review remain |
| AGENT-2 — read-only station discovery | Build held | AGENT-1; ST-1/ST-2 authoritative roster and schedule/library reads; MEDIA-1/2 evidence-backed readiness; exact-revision client transcripts. Plan/worker/as-run reads are optional and held on MCR-1/FEED-2. |
| AGENT-3 — draft and validate | Build held | AGENT-1, TPL-1, ST-2, MEDIA-2 and sponsor editing scope; no committed state change on failure |
| AGENT-4 — authorized commit and observe | Build/evidence held | AGENT-1–3, station transaction, MCR-1, FEED-2 and sponsor authorization policy; retry/restart proof |

`dl-pm` can add linked planning cards with these holds. `dl-po` owns the user workflow and approval criteria; `dl-architect` owns the access design and boundary review; `dl-qa` owns independent client, authorization, stale-revision, retry, and restart evidence. This note does not accept ADR-001, pass G0, or claim MCP compatibility.
