# Downlink work board — scoping draft

- **State:** [GitHub Project board](https://github.com/users/OnTheStruggleBus/projects/5); all items are Todo with the Readiness field below
- **Date:** 2026-12-11
- **Source:** [PO roadmap](roadmap.md), [channel-template architect handoff](architecture/channel-template-handoff.md), [agent-access architect handoff](architecture/agent-access-handoff.md), architect sessions [003](architecture/sessions/003-roadmap-scoping.md), [004](architecture/sessions/004-adversarial-seam-recovery.md), and [006](architecture/sessions/006-accepted-sd-seam.md), [2001 station operations research](research/2001-station-operations.md), and [HD/retired-hardware research](research/2001-2005-hd-hardware.md)
- **Gate:** G0 remains open. No item below implies gate passage or ADR acceptance.

Claim an item by recording the responsible role, exact Downlink revision, and any Oob revision used in its work record. Follow the acceptance criteria in the linked roadmap item. `dl-scrum` tracks claims and blockers; `dl-pm` checks gate and dependency fit. QA and architect review against exact revisions.

| Queue | Item | Lead role | Dependency or hold |
| --- | --- | --- | --- |
| Ready for scoping | [G0-1 — Pin four-wire contract](https://github.com/OnTheStruggleBus/downlink-project/issues/6) | `dl-architect` | Joint Oob review for any discrepancy |
| Ready for scoping | [G0-2 — G0 evidence packet](https://github.com/OnTheStruggleBus/downlink-project/issues/8) | `dl-qa` | Four logical wires: TS, library/listings per transport, reverse mirror |
| Ready for scoping | [HW-1 — Retired hardware inventory](https://github.com/OnTheStruggleBus/downlink-project/issues/26) | `dl-expert` | Nominate first model; label documented/implemented/verified per interface |
| Ready for scoping | [TPL-2 — Starter-template catalog](https://github.com/OnTheStruggleBus/downlink-project/issues/33) | `dl-po` | TPL-1, sponsor catalog choice, and staged self-authored or licensed media before a ready-to-air claim; genre examples are not exhaustive |
| Ready for design | [ST-1 — Identifiers and revisions](https://github.com/OnTheStruggleBus/downlink-project/issues/4) | `dl-architect` | Proposed per-channel revisions and multi-channel snapshot/commit model are in [station plan foundation](architecture/station-plan-foundation.md#proposed-authoritative-read-models); sponsor selects ETag/publication and snapshot consistency direction before schema build |
| Ready for design | [MEDIA-1 — Media intake and readiness](https://github.com/OnTheStruggleBus/downlink-project/issues/18) | `dl-architect` | Sponsor selects first self-authored source format; define QC/readiness and timing/profile compatibility for bumper and interruption assets |
| Ready for design | [HD-1 — SD/HD profile matrix](https://github.com/OnTheStruggleBus/downlink-project/issues/25) | `dl-architect`, `dl-expert` | Nominate first HD fixture and receiver; current binding remains SD |
| Ready for design | [TIME-1 — Timebase and timecode](https://github.com/OnTheStruggleBus/downlink-project/issues/16) | `dl-architect` | Independent 480i, 1080i and 720p expected values |
| Ready for design | [MCR-1 — Master Control events](https://github.com/OnTheStruggleBus/downlink-project/issues/15) | `dl-architect` | Sponsor sets minimum operating scope |
| Ready for design | [UP-1 — Logical uplink handoff](https://github.com/OnTheStruggleBus/downlink-project/issues/17) | `dl-architect` | Sponsor sets uplink fidelity; no physical RF implied |
| Ready for design | [MIR-1 — Oob lineup mirror](https://github.com/OnTheStruggleBus/downlink-project/issues/10) | `dl-architect` | Client behavior held on sponsor outage policy |
| Ready for design | [TPL-1 — Channel-template semantics](https://github.com/OnTheStruggleBus/downlink-project/issues/32) | `dl-architect` with `dl-po` | ST-1 and MEDIA-1 before schema/build; sponsor selects editable defaults and instance behavior |
| Ready for design | [CH-1 — All-channel coverage](https://github.com/OnTheStruggleBus/downlink-project/issues/35) | `dl-architect` | Define one-to-five channel roster, independent channel profiles (branding, genre, schedules/bumpers, interruptions, transcoding), Oob mirror mapping and capacity policy; FEED-1/2 and ADR-001 before feed build |
| Ready for design | [AGENT-1 — Station agent access contract](https://github.com/OnTheStruggleBus/downlink-project/issues/37) | `dl-architect` with `dl-po` | Sponsor workflow, approval, identity, and transport direction; review ST-1, TPL-1, MCR-1, FEED-2 before implementation |
| Ready for bench planning | [FEED-1 — Accepted SD sentinel feed verification](https://github.com/OnTheStruggleBus/downlink-project/issues/5) | `dl-dev-rf` | Positive `0x1FF9` no-PMT fixture and complete-TS negative control; observed verdict and negative rejection-rule fix held on Oob [#175](https://github.com/OnTheStruggleBus/oob-system/issues/175) |
| Design dependency | [STR-1 — Timed TS builder](https://github.com/OnTheStruggleBus/downlink-project/issues/19) | `dl-architect`, `dl-dev-rf` | TIME-1 and FEED-1 verdict before stream-shape freeze |
| Design dependency | [FEED-2 — Worker protocol](https://github.com/OnTheStruggleBus/downlink-project/issues/11) | `dl-architect` | TIME-1 and MCR-1; sponsor outage and ADR-001 disposition before build |
| Design dependency | [PUB-1 — Sideband layouts](https://github.com/OnTheStruggleBus/downlink-project/issues/9) | `dl-architect` | ST-1; joint Oob contract review |
| Design dependency | [MCR-2 — Graphics/audio break-in](https://github.com/OnTheStruggleBus/downlink-project/issues/22) | `dl-architect` | Later scope after MCR-1 and TIME-1 |
| Design dependency | [EAS-1 — Hardware boundary](https://github.com/OnTheStruggleBus/downlink-project/issues/23) | `dl-expert` → `dl-architect` | Later scope; named device and Downlink/Oob ownership decision |
| Design dependency | [SEAM-HD-1 — Versioned HD ingest](https://github.com/OnTheStruggleBus/downlink-project/issues/27) | `dl-architect`, Oob counterpart | HD-1, FEED-1, and [Oob HD issue](https://github.com/OnTheStruggleBus/oob-system/issues/174) |
| Design dependency | [QAM-1 — DCT and standalone receiver proof design](https://github.com/OnTheStruggleBus/downlink-project/issues/24) | `dl-architect`, Oob counterpart | Separate Oob DCT/clear-QAM verdicts, capacity and signaling bounds |
| Build hold | [MEDIA-2 — Ingest and stage fixtures](https://github.com/OnTheStruggleBus/downlink-project/issues/20) | `dl-dev-core` | MEDIA-1 and source-format direction |
| Build hold | [HD-2 — 1080i feed capture](https://github.com/OnTheStruggleBus/downlink-project/issues/29) | `dl-dev-core`, `dl-dev-rf` | HD-1, SEAM-HD-1, MEDIA-2, FEED-3, sponsor-confirmed fixture and same-profile fallback |
| Build hold | [HD-3 — 720p feed capture](https://github.com/OnTheStruggleBus/downlink-project/issues/30) | `dl-dev-core`, `dl-dev-rf` | HD-2, MEDIA-2, FEED-3, sponsor-confirmed order, independent 720p timing/fallback |
| Build hold | [ST-2 — Station state](https://github.com/OnTheStruggleBus/downlink-project/issues/3) | `dl-dev-core` | ST-1, MEDIA-2, and sponsor scope |
| Build hold | [FEED-3 — Continuity capture](https://github.com/OnTheStruggleBus/downlink-project/issues/13) | `dl-dev-core`, `dl-dev-rf` | Media, timebase, MCR, stream, uplink, bench, worker protocol, ADR-001 |
| Build hold | [MCR-3 — Neutral lab interruption](https://github.com/OnTheStruggleBus/downlink-project/issues/21) | `dl-dev-core`, `dl-dev-rf` | Later scope after MCR-2, FEED-3, sponsor direction |
| Build hold | [HW-2 — Named retired-device adapter](https://github.com/OnTheStruggleBus/downlink-project/issues/28) | `dl-dev-core` or `dl-dev-rf` | HW-1, named device, interface contract, isolated bench |
| Build hold | [PUB-2 — Three transport publication](https://github.com/OnTheStruggleBus/downlink-project/issues/7) | `dl-dev-core` | ST-2, PUB-1 |
| Build hold | [TPL-3 — Channel-local template customization](https://github.com/OnTheStruggleBus/downlink-project/issues/34) | `dl-dev-core` | TPL-1, ST-2, MEDIA-2, and sponsor-approved editing scope |
| Build hold | [CH-2 — Multi-channel feed coverage](https://github.com/OnTheStruggleBus/downlink-project/issues/36) | `dl-dev-core`, `dl-dev-rf` | CH-1, ST-2, MEDIA-2, FEED-3, MIR-1, per-channel bindings; demonstrate 2 and 5 channels and measure five-pipeline capacity; capture evidence remains pending |
| Build hold | [AGENT-2 — Read-only station discovery](https://github.com/OnTheStruggleBus/downlink-project/issues/39) | `dl-dev-core` | AGENT-1, ST-1/ST-2/CH-1 authoritative roster/profile/schedule; MEDIA-1/2 readiness; MCR-1 interruption reads; client transcripts required. Plan/worker/as-run reads also require FEED-2/MCR-1 |
| Build hold | [AGENT-3 — Draft and validate changes](https://github.com/OnTheStruggleBus/downlink-project/issues/40) | `dl-dev-core` | AGENT-1, TPL-1, CH-1, ST-2, MEDIA-1/2, MCR-1, TIME-1, sponsor editing scope and approval surface; per-channel validation and multi-channel transaction design; drafts cannot change committed state |
| Build hold | [AGENT-4 — Authorized commit and observation](https://github.com/OnTheStruggleBus/downlink-project/issues/38) | `dl-dev-core` | AGENT-1–3, station transaction, MCR-1, FEED-2, and sponsor authorization; retry/restart evidence held |
| Evidence hold | [INT-1 — Integration verdict](https://github.com/OnTheStruggleBus/downlink-project/issues/12) | `dl-qa` | Four logical contracts including MIR-1; sidebands across three transports |

Move a row only when its dependency and evidence state changes. Marshal or an authorized collaborator alone dispositions a gate. The GitHub Project's Readiness field mirrors this queue.

Oob [HD issue #174](https://github.com/OnTheStruggleBus/oob-system/issues/174) and [input-shape bench #175](https://github.com/OnTheStruggleBus/oob-system/issues/175) remain evidence work. [Oob PR #177](https://github.com/OnTheStruggleBus/oob-system/pull/177) accepted the SD-only ADR-006 and sentinel seam note; [session 006](architecture/sessions/006-accepted-sd-seam.md) records why the capture and HD issues remain open. Oob's own gate and ADR rules govern its work.
