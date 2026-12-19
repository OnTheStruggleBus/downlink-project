# Station plan foundation

- **State:** Provisional in-process model for the first slice; architect and sponsor review pending
- **Implementation branch base:** Downlink `c38feba` (open PR #14 documentation head)
- **Governing work:** [ADR-000](../ADR-000-bootstrap.md), [proposed ADR-001](../ADR-001-station-runtime.md), [roadmap](../roadmap.md), [board](../board.md), and the [station-side seam](seam-contract.md)

This scaffold gives the station one place to express local channel and item IDs, separate nonzero schedule and library revisions, media readiness, Master Control event kinds, and candidate playout plans. `dl-dac` currently holds station state values and `dl-mcp` the event and plan values. These are provisional module locations, not final service or crate boundaries. `dl-mux` remains a placeholder.

Readiness advances `Pending → Inspected → Staged`, with rejection from pending or inspected. Only staged media may enter a candidate plan. Each plan identifies one channel, one active item, and a distinct staged fallback; it carries both station revisions and its own plan revision. `StationPlayoutPlans` checks that a locally supplied configured-channel roster has exactly one candidate plan per channel, with no extra plans. The first integration proof still uses one channel, but the station model must account for every configured channel. These constructors do not verify media bytes, codec profile, timing, durable staging, feed startup, or worker acknowledgement. The event vocabulary is `Cued`, `Taken`, `FallbackTaken`, and `ItemEnded`, each associated with a channel and plan revision. It does not yet impose event order, timestamps, or an as-run storage format.

## Proposed authoritative read models

**Status:** Proposed architecture for ST-1 and AGENT-2; sponsor/architect disposition and implementation evidence pending. This defines logical ownership and read semantics, not a database, crate boundary, MCP wire schema, or Oob interface.

One Downlink station authority owns committed station configuration, schedule, library metadata, media-readiness evidence, and playout plans. A station query service is the only read boundary for agents and future operator clients. It reads committed state; it does not construct answers from caller-supplied rosters, readiness arguments, fixtures, worker-local memory, or Oob endpoints. Physical storage and module placement remain open.

| Read model | Authoritative source and minimum contents | Revision source |
| --- | --- | --- |
| Configured channel roster | Downlink station configuration; stable local `channel_id`, configured/active state, and roster revision. Oob lineup/VCM mapping is a separate read-only mirror and is not the station roster. Version 1 enforces a maximum roster size of five as product policy. The authoritative model, persistence, and query interface are roster-driven rather than five-slot structures, so later versions can raise the cap after a new capacity decision. | `roster_revision` |
| Channel profile | Per-channel brand profile and asset references, extensible genre/template identity/version, and selected transcoding profile/configuration. Shared library assets may be referenced. Branding source/binding to Oob's read-only brand-slot metadata needs explicit seam review; no new Oob field is presumed. | `channel_config_revision` per channel |
| Schedule | Per-channel committed entries with local `channel_id`, start instant, duration, `program_id`, optional episode identity, and bumper placements. The schedule transaction carries an explicit internal `program_id`/`episode_id` to `item_id` playout binding; a matching title is never a join key. This internal binding is not added to the Oob listings record. | `schedule_revision` per channel, advancing with entries, bumper placements, and playout-item bindings |
| Interruption schedule | Per-channel planned station-program interruptions, distinct from cable-wide EAS/plant behavior and independent of the normal schedule. | `interruption_schedule_revision` per channel |
| Library item and readiness | Downlink library metadata using the seam's item identity/title/duration/parental/content type/artwork references, plus readiness derived from recorded inspection/QC and staged derivative evidence. Readiness is per item and playout derivative/profile; caller-supplied enum values are not evidence. Discovery can return metadata and references, never media or artwork bytes. | `library_revision` for library metadata; readiness evidence identifies its item/derivative version, profile, QC result, and evidence revision. Whether readiness changes also advance a public library ETag is a ST-1/PUB-1 decision; no new Oob field is implied. |
| Channel playout | The committed plan for a channel: channel-scoped plan revision, selected item and fallback, and the source revision vector used to validate it. Candidate drafts are not part of this view. | Per-channel `plan_revision` plus `validated_against` config/schedule/interruption/library and relevant readiness evidence revisions |
| Worker observation | The worker's observed plan revision and state (`pending`, `acknowledged`, or `failed`) with observation time. It is an observation, not station authority and not proof of a take. | Worker acknowledgement identity and `observed_at`; it must match a plan revision before being attributed to that plan. |
| As-run event | Append-only Master Control events for actual cue/take/end/fallback outcomes, with channel, plan revision, event kind, UTC occurrence time, and frame/time facts when available. Never infer an event from a committed schedule or worker acknowledgement. | Event identity, event time, plan revision; event ordering/persistence details belong in MCR-1. |

### Revision and snapshot rules

Use a revision vector rather than one synthetic station version: `roster_revision`, per-channel `channel_config_revision`, `schedule_revision`, `interruption_schedule_revision`, `plan_revision`, shared `library_revision`, and relevant per-item/derivative media-readiness evidence versions. Transcoding pipeline/profile configuration is part of each channel's config revision; processing outputs/readiness identify their derivative and profile versions. A multi-channel response carries a roster revision plus a separate source vector per channel. A response reports only revisions of sources that contributed to it. Each committed plan carries its own `validated_against` vector including applicable shared library and readiness revisions; current source revisions are not conflated with those used at validation. Worker observations and as-run events carry their matching channel and plan revision.

For multi-channel writes, approval binds to a `station_commit_id`, the exact sorted channel set, and the base revision vector for every affected channel plus shared library/readiness dependencies. Validation and the station-state commit are atomic across that set: if any base revision is stale or any channel fails validation, no channel's committed state changes. A successful commit records the resulting per-channel revisions under that commit ID. Worker delivery and acknowledgement happen independently per channel after commit and do not roll back station state; partial worker application is reported as such and requires reconciliation. Approval expires or is invalidated by any change to the bound channel set or revisions.

Every returned plan also carries a derived `validation_status`: `current` when all relevant `validated_against` revisions match the authoritative sources, `stale` when a comparable source revision or readiness evidence version has advanced, and `unknown` when a source is unavailable or its revision cannot be compared. This status describes the plan's validation against current data; it is separate from query freshness and worker state. `stale` or `unknown` never commands an active worker to stop.

The query service reads a coherent committed snapshot from the station authority. If storage later spans sources that cannot provide one coherent snapshot, the response must expose the separate source revisions and mark cross-source consistency `unverified`; the service must not claim an atomic pair. A schedule, channel-profile, interruption-schedule, or library change makes the relevant plan's `validated_against` vector older than current data. It requires revalidation before a new plan is committed, but it does not by itself interrupt an already active worker plan; restart and live-plan behavior remain governed by ADR-001/MCR-1/FEED-2. A draft or partial write never appears as committed state.

These local revision identities do not automatically equal Oob's `library_etag` or `listings_etag`. ST-1/PUB-1 must define their mapping and cross-transport consistency before publication. This read model adds no field to the accepted seam and no Oob write path.

### Read result and freshness semantics

Each query result has `state`, `queried_at_utc`, `freshness`, and an optional stable reason code. `state` is `present`, `absent`, or `unavailable`. A successful collection query with zero rows is `present` with an empty collection. `absent` means the authority answered and the requested identifier or record does not exist. `unavailable` means the authority could not establish the answer; clients must not interpret it as empty or absent. `source_revisions` and `source_observed_at_utc` are present when an authoritative source supplied the answer, including an authoritative `absent` result; they are omitted when no source could be read. `queried_at_utc` is the request time and is not a substitute for source observation time.

`freshness=current` means each returned value came from its authoritative committed source; it says nothing about cross-source atomicity. `stale` is allowed only if an explicitly approved cache policy returns an older validated snapshot with its source revisions and age visible. The first AGENT-2 increment has no stale-cache path: an authority outage returns `unavailable` with `freshness=unknown`. `unknown` also applies to provisional fixtures or sources without a trustworthy observation time; such values cannot satisfy an authoritative discovery claim. Freshness thresholds, if a cache is later approved, are a separate policy decision. For a multi-source result, include a consistency marker (`coherent` or `unverified`) separately from freshness.

### Query boundary for AGENT-2

The logical service exposes the configured roster (version 1: up to five), per-channel profile, schedules, bumper and interruption schedules, plan/worker observations/as-run summary, and shared library metadata/readiness evidence. Use bounded batches or pagination so larger future rosters do not require a new read model. The MCP adapter may expose resources for those reads and a read-only `list_channels` tool, but it calls this service instead of crate internals. It has no draft, commit, take, feed-control, media-blob, or Oob-write capability. Exact resource URI and tool names remain subject to AGENT-1's protocol selection.

AGENT-2 is implementable only when each advertised field has an authoritative source and the result reports its revision and observation time. Roster/profile/schedule/interruption reads need committed station configuration; library reads need stable identifiers and committed revisions; media readiness and transcoding outputs need MEDIA-1/2 evidence; plan and worker observations need MCR-1/FEED-2 interfaces; durable as-run reads need MCR-1. Until a source exists, the service returns `unavailable` or omits that optional capability. It never substitutes a fixture value while labeling it current. Capacity and independence claims require fixtures and observations at one, two, and five channels.

### Adversarial review adjustments

Author review against baseline `ef0f6dc216def8188b0938ddf1d015f88da4aee8` found these ambiguities; this proposal resolves them as follows:

| Finding | Adjustment |
| --- | --- |
| A channel response could mix current schedule/library revisions with an older plan and make the plan look current. | Report current source revisions separately from the plan's `validated_against` vector; expose plan staleness without implying that the active worker must stop. |
| An unavailable source cannot truthfully provide its revision or source observation time. | Separate always-present `queried_at_utc` from optional source revisions and `source_observed_at_utc`; unavailable answers omit source metadata. |
| Listings use `program_id`, while station playout uses `item_id`; title-based matching would be ambiguous. | Require an explicit schedule-owned program/episode-to-item binding, versioned with `schedule_revision`; keep it internal and out of the Oob listings contract. |
| A global library revision change could be misread as invalidating active output. | Require revalidation before a new plan commit; leave active-worker continuation and restart behavior to ADR-001/MCR-1/FEED-2. |
| Empty, absent, unavailable, and cached-stale results could be conflated. | Define each result state separately; the first increment serves no stale cache and returns unavailable during authority failure. |

### Architect review follow-up

`dl-architect` reviewed PR #47 at exact revision `79de41abcbf28ab3028117db4a5bc079cb47d563` and reported no seam or gate drift, plus two findings:

| Finding | Resolution in this revision |
| --- | --- |
| **Medium:** Plan freshness was not directly observable from its `validated_against` vector. | Add `validation_status` (`current`, `stale`, `unknown`) derived from current authoritative revisions and readiness evidence; specify that it is observational and cannot stop active output. |
| **Low:** AGENT-1's “Design ready” label overstated readiness while sponsor and protocol decisions remained open. | Change the story status to “PO workflow proposal ready; full access design in progress; implementation held.” |

## Reusable channel templates

A `ChannelPlanTemplate` supplies a name, an open-ended genre label, a default active item, and a default fallback item. The same template can be instantiated for multiple channels. Each instance may override its active item and fallback without changing the base. The selected assets must still pass the plan's staged-media and distinct-fallback checks. Mystery, Reality, and Cartoons are examples of labels; they are not a complete or closed genre list. Templates are local planning defaults, not automatically generated schedules or proof that an asset suits a genre.

The genre taxonomy, starter catalog, template identifiers/versioning, ownership and persistence, scheduling blocks, operator editing workflow, and relationship to library metadata require architect and product review. These values are not cross-repo records and do not change Oob's lineup or the SD feed seam. An arbitrary genre label may be added without a code change; a curated collection of useful bases should be designed with programming requirements and self-authored content, rather than inferred from this scaffold.

## Decisions to review before dependent builds

1. **ST-1 and publication:** Sponsor and architect must choose whole-snapshot versus per-manifest revision/ETag semantics, atomic publication, and consistency when Oob polls library and listings independently. The two local revisions are not a wire schema or a consistency guarantee.
2. **MEDIA-1 and TIME-1:** Define inspection evidence, staging durability, source format, codec/profile identity, UTC/timecode/frame conversion, and whether rejected media can be re-ingested under a new identity. The current readiness enum does not claim inspection happened.
3. **MCR-1 and FEED-2:** Define event order and as-run timestamps, per-channel plan acknowledgement, stale/duplicate rejection, reconciliation after restart, worker lease/outage alarms, and atomic transport. The plan set and template instances are only candidate values; no independent worker or channel feed is implemented. ADR-001 remains proposed.
4. **Cross-repo seam:** The accepted Oob SD-only input design uses a no-payload PAT sentinel PID `0x1FF9` and omits input PMT/CAT/SI. It has no captured verdict. The local `ChannelId` is deliberately not mapped to the 16-bit PAT program number; that mapping and Oob #175's negative-fixture rule require architect/Oob review. HD and receiver policies remain proposed.

An in-memory fixture may test these proposed model rules, but it is not an authoritative discovery source and cannot satisfy AGENT-2 evidence. Architect and sponsor review must define how the station roster is reconciled with Oob's read-only lineup mirror, how schedule and library revisions pair across publication, and how independent channel feeds are supervised and monitored. Persistent schedule/library storage, sideband publication, feed construction, and a worker protocol retain their design and evidence dependencies. No Oob write path, Console, or RF output is included.
