# V1 execution start — product-owner handoff

- **Status:** Initial working plan; proposals and handoffs, not implementation approval, acceptance, an ADR disposition, or a gate decision
- **Date:** 2026-12-26
- **Role:** `dl-po`; prepared against Downlink revision `e34e5c32bcc5468b443076dc4713393eb8d240b2` and the existing documents in that revision
- **Authority:** Sponsor-authorized v1 outcomes and acceptance targets remain in the [v1 MVP roadmap](v1-mvp-roadmap.md); card dependencies remain in the [work board](../board.md) and [roadmap](../roadmap.md). This plan adds no product scope.

## First outcome

Start with a repeatable path from a self-authored source to **locally verified, staged media** for one channel and its separate fallback. This is the first implementation handoff identified by the v1 roadmap. It does not itself produce an on-air stream, prove Oob acceptance, or establish five-channel capacity. Design the identities and authority for a roster of up to five channels now, so the first slice does not require fixed channel slots or conflate separate channel state.

The starting point is a buildable scaffold with provisional in-memory models; a `Staged` enum value alone is not evidence that bytes were inspected, verified, or staged. The accepted SD seam is a design contract; its wire verdict remains pending. G0 remains open and requires a reviewed seam, buildable workspace, and a four-wire validation plan, followed by owner disposition; G0 does not require completed captures.

## First work packages

| Order | Handoff and output | Ready work | Condition before dependent implementation |
| --- | --- | --- | --- |
| 1 | `dl-pm` → `dl-qa` and `dl-architect`: refresh the G0 packet | Identify the exact workspace and seam revisions, record workspace-check results, and prepare a recipe for the program feed, library, listings and read-only mirror. Library and listings each need HTTPS, rsync and FTP coverage. Identify fixture inputs, inspection method, expected results, and missing prerequisites. | Marshal or an authorized collaborator dispositions G0; a recipe is not a capture or a wire verdict. |
| 2 | `dl-architect` → `dl-pm` and `dl-po`: MEDIA-1 and TRANSCODE-1 design | Propose source/derivative identity, inspection and QC evidence, staged-file durability, failure and retry behavior, available-space handling, provenance, local versus read-only share intake, and a replaceable process adapter. Compare candidate source formats and package modes. | Sponsor source-format direction, reviewed MEDIA-1 and TRANSCODE-1, and the roadmap's applicable dependencies before MEDIA-2/TRANSCODE-2. No backend or distribution mode is adopted here. |
| 3 | `dl-architect` → `dl-pm`: ST-1 and CH-1 design | Specify committed station authority, revision vectors, channel roster/cap, and internal schedule-to-item bindings using the existing [station plan foundation](../architecture/station-plan-foundation.md). Bring a concrete publication consistency recommendation for owner review. | Joint review and the existing ST-2 dependencies before station-state implementation. Local revisions are not automatically Oob ETags. |
| 4 | `dl-qa` with `dl-dev-rf` → `dl-architect`: FEED-1 bench preparation | Specify a self-authored sentinel-PAT positive fixture, negative-control expectations, independent TS inspection, named Oob revision/parser and isolated path. Record the unresolved negative-fixture rule and PAT program-number mapping. | Oob counterpart reconciliation and a recorded ingest verdict before stream-shape freeze and the dependent feed build. Fixture preparation is not an interoperability verdict. |
| 5 | `dl-dev-core` → `dl-qa` → `dl-architect` → `dl-po`: first implementation | Once the prerequisites above are met, implement the approved media intake/staging slice and demonstrate the named software transcoder build and profile as required by TRANSCODE-2. Test normal and failed imports against independently stated outcomes. | Feed continuity, network soak, publication, backup restore, and MCP operations retain their own design, dependency, and evidence holds. |

The order identifies the first handoffs, not a mandatory serial schedule: QA can prepare recipes while the architect develops media and authority proposals. Each role records the exact revision reviewed; the work board remains the source of claim and readiness status.

## Product acceptance for the first media slice

These criteria refine the existing roadmap for planning; they do not replace MEDIA-1/2 or TRANSCODE-1/2 acceptance.

1. An operator can identify a self-authored or licensed source and see its provenance, stable identity, inspection result, selected derivative/profile, and readiness evidence. Marshal has selected a short self-authored FFV1/PCM Matroska fixture as the first source-format direction; exact profile and QC remain open.
2. A successful import produces a locally staged derivative with recorded byte identity and technical inspection/QC evidence. The active item and distinct fallback are both staged locally before they can be selected for a plan.
3. Incomplete, corrupt, unsupported, inaccessible, or insufficient-space inputs cannot become ready. Results identify the failure; a retry or reinspection must not silently reuse invalid evidence. Architect defines exact transitions and cleanup semantics.
4. A read-only NFS/SMB source may supply intake; after verified local staging, loss of that share must not invalidate access to the staged bytes. This slice alone does not prove uninterrupted playout.
5. The external processing boundary reports executable discovery, version/capability, start, completion, cancellation, timeout, and failure. A software profile claim identifies the host and exact build. Any acceleration or distribution claim requires the separate evidence and review specified in the roadmap.
6. QA records fixtures and expected/observed results, including failed inputs and the exact candidate revision. No fixture is represented as authoritative production state or an Oob acceptance result.

## Decisions to bring to Marshal

| Decision | Proposed material for review | Consequence of deferral |
| --- | --- | --- |
| Minimum QC and source details | Marshal selected a short self-authored FFV1/PCM Matroska fixture; define exact profile, tooling, storage, and independent inspection. | MEDIA-1 can be drafted; MEDIA-2 remains held on its remaining dependencies. |
| Publication revision and cross-poll consistency | Marshal endorsed coherent generations with distinct ETags as the starting direction; architect and Oob counterpart must review atomic publication, independent polling, recovery, and revision mapping. | ST-1 design can proceed; publication schema/build remains held. |
| ADR-001 and control-outage policy | Present the existing proposal, a measurable outage threshold, fallback behavior, and failure/recovery consequences for disposition. | Worker and continuity implementation remain held. |
| Mirror outage policy | Compare continuing a previously validated mapping with stopping or disarming future changes; define stale/changed mapping intervention and expose freshness. | Mirror behavior and related integration verdict remain held. |
| Minimum Master Control scope and logical uplink fidelity | Present automated and manual take, fallback, alarms and as-run as choices within the existing roadmap; distinguish the monitored logical handoff from any future physical chain. | MCR/UP-dependent feed work remains held. |

MCP identity, protocol, authorization enforcement and operator-approval surface also need design and owner direction before their dependent implementation. Owner decisions do not themselves constitute review, implementation evidence, or a gate disposition.

## Evidence and handoff

For G0, QA prepares a validation plan for the four logical contracts. For later interoperability, keep fixture inputs, captures or transcripts, expected and observed results, analyzer versions, exact Downlink/Oob revisions, and verdicts together under `lab/captures/`. Use self-authored or licensed media and the isolated lab path. Local tests cannot substitute for an Oob consumer verdict; a receiver-specific claim needs its own separately scoped evidence.

**Next handoff:** `dl-pm` checks this product ordering and existing dependency holds; `dl-architect` prepares MEDIA-1/TRANSCODE-1 options and ST-1 publication recommendation; `dl-qa` prepares the G0 recipe and first-slice fixture matrix. No work item, ADR, or gate is accepted by this handoff.
