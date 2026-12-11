# Station plan foundation

- **State:** Provisional in-process model for the first slice; architect and sponsor review pending
- **Implementation branch base:** Downlink `c38feba` (open PR #14 documentation head)
- **Governing work:** [ADR-000](../ADR-000-bootstrap.md), [proposed ADR-001](../ADR-001-station-runtime.md), [roadmap](../roadmap.md), [board](../board.md), and the [station-side seam](seam-contract.md)

This scaffold gives the station one place to express local channel and item IDs, separate nonzero schedule and library revisions, media readiness, Master Control event kinds, and candidate playout plans. `dl-dac` currently holds station state values and `dl-mcp` the event and plan values. These are provisional module locations, not final service or crate boundaries. `dl-mux` remains a placeholder.

Readiness advances `Pending → Inspected → Staged`, with rejection from pending or inspected. Only staged media may enter a candidate plan. Each plan identifies one channel, one active item, and a distinct staged fallback; it carries both station revisions and its own plan revision. `StationPlayoutPlans` checks that a locally supplied configured-channel roster has exactly one candidate plan per channel, with no extra plans. The first integration proof still uses one channel, but the station model must account for every configured channel. These constructors do not verify media bytes, codec profile, timing, durable staging, feed startup, or worker acknowledgement. The event vocabulary is `Cued`, `Taken`, `FallbackTaken`, and `ItemEnded`, each associated with a channel and plan revision. It does not yet impose event order, timestamps, or an as-run storage format.

## Reusable channel templates

A `ChannelPlanTemplate` supplies a name, an open-ended genre label, a default active item, and a default fallback item. The same template can be instantiated for multiple channels. Each instance may override its active item and fallback without changing the base. The selected assets must still pass the plan's staged-media and distinct-fallback checks. Mystery, Reality, and Cartoons are examples of labels; they are not a complete or closed genre list. Templates are local planning defaults, not automatically generated schedules or proof that an asset suits a genre.

The genre taxonomy, starter catalog, template identifiers/versioning, ownership and persistence, scheduling blocks, operator editing workflow, and relationship to library metadata require architect and product review. These values are not cross-repo records and do not change Oob's lineup or the SD feed seam. An arbitrary genre label may be added without a code change; a curated collection of useful bases should be designed with programming requirements and self-authored content, rather than inferred from this scaffold.

## Decisions to review before dependent builds

1. **ST-1 and publication:** Sponsor and architect must choose whole-snapshot versus per-manifest revision/ETag semantics, atomic publication, and consistency when Oob polls library and listings independently. The two local revisions are not a wire schema or a consistency guarantee.
2. **MEDIA-1 and TIME-1:** Define inspection evidence, staging durability, source format, codec/profile identity, UTC/timecode/frame conversion, and whether rejected media can be re-ingested under a new identity. The current readiness enum does not claim inspection happened.
3. **MCR-1 and FEED-2:** Define event order and as-run timestamps, per-channel plan acknowledgement, stale/duplicate rejection, reconciliation after restart, worker lease/outage alarms, and atomic transport. The plan set and template instances are only candidate values; no independent worker or channel feed is implemented. ADR-001 remains proposed.
4. **Cross-repo seam:** The accepted Oob SD-only input design uses a no-payload PAT sentinel PID `0x1FF9` and omits input PMT/CAT/SI. It has no captured verdict. The local `ChannelId` is deliberately not mapped to the 16-bit PAT program number; that mapping and Oob #175's negative-fixture rule require architect/Oob review. HD and receiver policies remain proposed.

The next core task can build an in-memory, single-authority station fixture around these values and test per-channel plan coverage, revision progression, and readiness transitions. Architect and sponsor review must define how the station's configured roster is reconciled with Oob's read-only lineup mirror, and how independent channel feeds are supervised and monitored. Persistent schedule/library storage, sideband publication, feed construction, and a worker protocol wait for their design and evidence dependencies. No Oob write path, Console, or RF output is included.
