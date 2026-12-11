# Session 001 — Station runtime and authority

- **State:** Runtime direction chosen; follow-up design open
- **Started:** 2026-12-10
- **Sources:** Downlink [ADR-000](../../ADR-000-bootstrap.md) and [seam contract](../seam-contract.md); Oob proposed ADR-006 and `docs/architecture/downlink-seam.md` in `adr/batch-downlink-dcii-scope-correction`, as read for bootstrap
- **Outcome so far:** one modular authoritative station process, with the last program feed held through its control restart, selected in this chat. [Proposed ADR-001](../../ADR-001-station-runtime.md) records the design consequence; implementation details remain open.

## Goal

Choose the smallest station runtime shape that can publish a real schedule and library record, drive one program-feed channel, and consume Oob's read-only lineup mirror. Preserve Downlink's independent decisions and one write path per repo.

## Fixed boundary

| Flow | Authority | Direction | Constraint |
| --- | --- | --- | --- |
| Station schedule and library | Downlink | Local station writes; Oob pulls | Oob cannot edit schedule or library |
| Program feed | Downlink produces; Oob validates and adapts | Downlink → Oob | 188-byte TS with input PAT, elementary PIDs and PCR; Oob owns downstream PSI/SI |
| Library and listings sidebands | Downlink publishes | Downlink → Oob pull | Common records over HTTPS, file-drop/rsync, and FTP |
| Lineup, VCM, brand-skin slot | Oob | Oob → Downlink read-only pull | No Downlink write-back or offline authority |

The three bootstrap crates are placeholders. `dl-mux` currently names schedule DB and sideband assembly because the bootstrap requested it; that does not settle whether those concerns remain in one crate or process.

## Runtime shape to decide

**Option A — modular station process for the first slice (selected).** One deployable owns the station write path and transaction boundary. Separate Rust modules or crates handle schedule, library, publication, and playout planning. A minimal feed-continuity worker must have an independent lifetime from the control process so a control restart does not end the active feed. This gives a clear source of truth and simple local revision publication; the worker needs a precise handoff and recovery protocol.

**Option B — separate station services from the start.** Split control, schedule, library, publisher, and Master Control into deployables. This isolates failures and allows independent scaling, but requires distributed revision coordination, service discovery, and more operational work before the first wire capture.

**Option C — file-first station pipeline.** Author schedule and metadata in versioned files, generate all sideband outputs and program-feed plans from a snapshot. This simplifies reproducible fixtures and offline operation, but live operator edits need a transactional write layer and conflict handling before it becomes a station control plane.

The first slice can use files as fixtures under either A or B. The choice is about the authoritative runtime and failure boundary, not whether fixtures exist.

## Proposed first vertical slice

1. Import one self-authored clip and one channel's schedule into Downlink-controlled state.
2. Pull Oob's lineup/VCM mirror and bind the schedule channel to a virtual channel without writing Oob.
3. Publish one library and listings revision through the default JSON/HTTPS shape; compare its records with file-drop and FTP representations.
4. Emit a short program-feed TS fixture with observed PIDs, PES, and PCR. Validate it against the seam shape, then capture Oob's ingest response separately.
5. Preserve revision identifiers and evidence so the same schedule state can be traced through all three sideband transports and the program feed.

This is a proposed architecture slice, not an approved feature plan. The first capture may force a seam amendment.

## Contract questions for the bench

- **Input PAT without PMT:** determine the exact PAT program-map reference and how Oob's ingest handles the absent input PMT before it composes downstream tables. No claim of interoperability is made until a packet capture and ingest test settle this.
- **PCR ownership:** specify timestamp continuity through restarts, source switches, and Oob's adapter; measure rather than infer from the sender implementation.
- **Revision consistency:** decide whether library and listings ETags identify whole snapshots or individual manifests, and how Oob detects a consistent pair when it polls them independently.
- **Offline behavior:** define whether station playout continues when Oob's lineup mirror is unavailable, and which last-seen revision, if any, may be used. The mirror remains read-only.
- **FTP and file-drop layout:** exact filenames, atomic publication mechanism, and blob-reference syntax remain open in the Oob seam note. Capture a representative transfer before freezing them.

## Session choices

1. **Authoritative runtime:** Option A, one modular station process. Selected by the user in this chat; files may still be fixtures and exports.
2. **Control restart:** hold the last program feed. Selected by the user in this chat. The feed sender must outlive a restart of the authoritative control process and maintain a valid timed stream. Session 002 selected a designated fallback loop when the active item ends; the recovery handoff remains open.

## Next artifact

Resolve the worker's lease, restart handoff, and end-of-item behavior in [session 002](002-feed-continuity.md). Keep seam feasibility questions as explicit conditions and attach capture evidence before promoting any wire claim to verified.
