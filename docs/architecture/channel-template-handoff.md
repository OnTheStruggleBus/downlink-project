# Channel templates and all-channel coverage — architect handoff

- **Status:** Proposed design boundary and PM handoff; no ADR or gate disposition
- **Reviewed:** Downlink `de4bb72352231e263020b29f3a70274215a27b59` (draft [PR #31](https://github.com/OnTheStruggleBus/downlink-project/pull/31)) plus the PO's [TPL-1–3 and CH-1–2 stories](../roadmap.md); Oob accepted SD seam at `ff8bcfc348460ff82645f9113dacf54235e3aad6`
- **Governing:** [ADR-000](../ADR-000-bootstrap.md), [proposed ADR-001](../ADR-001-station-runtime.md), [station-side seam](seam-contract.md), and the [current scaffold](station-plan-foundation.md). G0 remains open.

## Proposed boundaries

Downlink's station control authority owns template definitions, channel-local overrides, configured-channel state, schedule writes, and revision publication. A reusable **programming template** should express editable scheduling defaults; a **channel instance** should retain the chosen template version and local overrides; a **committed schedule** should be the authoritative result; and an immediate **playout plan** should carry only the selected ready assets and worker-facing state. The worker remains a consumer of committed plans, never a template editor or second schedule authority. No final crate or process boundary is selected here.

Draft PR #31's `ChannelPlanTemplate` is a provisional in-process convenience for active-item and fallback defaults. Its name and open-ended genre label do not create a schedule. Instantiation currently loses template identity/version and override provenance in `PlayoutPlan`; callers supply readiness without media evidence. It therefore supports neither a durable user template workflow nor TPL-3's full acceptance criteria. Treat these types as a scaffold to revise after TPL-1, ST-1, and MEDIA-1, rather than a frozen schema.

Version 1 supports one to five configured channels, each with independent branding, genre/template, schedule and bumpers, interruption schedule, and SD-conforming transcoding pipeline. The first SD capture stays a one-channel proof. CH-1 must specify roster authority, active/inactive state, reconciliation with Oob's read-only lineup and per-channel brand-slot mapping, per-channel failure isolation, and control-restart behavior; CH-2 must demonstrate the two- and five-channel cases and measure capacity before claiming five-channel support. Keep the channel model roster-driven so a later limit increase does not require schema redesign; each increase still needs a measured operating envelope. Cross-repo brand support needs observed per-channel verdicts. It must not add an Oob write path.

## Decision and evidence holds

1. **Sponsor and PO — template product shape:** Choose the first useful catalog, editable scheduling fields, channel override workflow, and whether catalog entries may be empty drafts. Mystery, Reality, and Cartoons are examples, not a closed genre enum. No catalog entry is ready to air until its referenced media and fallback are staged and verified.
2. **Architect and sponsor — station authority:** ST-1 must decide template identity/version, instance provenance, revision/ETag pairing, and how template edits affect existing schedules. MEDIA-1 must define QC and staging proof. TIME-1 and MCR-1 then define scheduling and event timing; ADR-001 and FEED-2 govern durable worker plans and restart reconciliation.
3. **Architect with Oob counterpart — channel mapping:** MIR-1 and CH-1 must reconcile Downlink's configured roster with Oob's read-only `GET /lineup` and binding IDs, including the still-open 16-bit PAT program-number mapping. Any new field in library/listings records or changed program-feed binding requires a field-level seam amendment and both-revision review **before** implementation. Internal template metadata alone changes no Oob contract.
4. **QA and RF — observed feeds:** FEED-1 must capture the accepted SD no-input-PMT shape with no-payload PAT sentinel `0x1FF9` and resolve Oob #175's negative-fixture rule. CH-2 follows FEED-3 and needs separate TS/PID/PCR/codec and Oob ingest observations for each tested binding. Its five-channel concurrent soak must report per-channel continuity/PCR/codec, peak resource use/headroom, and injected failure isolation; a two-channel fixture cannot establish five-channel capacity or HD/receiver acceptance.

## PM card disposition

| Story | Proposed readiness | Key dependency or hold |
| --- | --- | --- |
| TPL-1 — template semantics | Design ready | ST-1 and MEDIA-1 before schema or build; sponsor product choices |
| TPL-2 — starter catalog | Scoping ready | TPL-1, sponsor catalog choice, self-authored or licensed staged media before ready-to-air claim |
| TPL-3 — channel customization | Build held | TPL-1, ST-2, MEDIA-2, approved editing scope; independent values per channel |
| CH-1 — all-channel coverage | Design ready | Roster and Oob mirror mapping, sponsor operating policy; FEED-1/2 before feed build |
| CH-2 — multi-channel feed evidence | Build and capture held | CH-1, ST-2, MEDIA-2, FEED-3, MIR-1, per-channel bindings and Oob verdicts |

`dl-pm` may add these as linked planning cards with the holds intact. `dl-po` owns catalog and user-facing acceptance choices; `dl-architect` owns the unresolved boundary designs; `dl-qa` owns evidence review. No story or current unit test passes G0 or accepts ADR-001.
