# ADR-001 — Station runtime and feed continuity

- **Status:** Proposed; runtime direction selected in architecture session 001, owner disposition pending
- **Date:** 2026-12-10
- **Deciders:** Downlink owner or authorized collaborator for formal acceptance
- **Session:** [001 — Station runtime and authority](architecture/sessions/001-station-runtime.md)

## Context

Downlink owns the authoritative station schedule and library, publishes three sideband transports, and emits a timed program feed to Oob. The user selected one modular station process for the first working slice and asked that the last feed remain on air through a station control-process restart. The bootstrap crates do not decide process boundaries.

## Proposed decision

Use one modular authoritative station process for station writes, schedule/library state, revision publication, and playout decisions. Keep its internal modules and crate boundaries open until interfaces are designed. Run a minimal program-feed continuity worker with an independent lifetime from the control process. The worker continues the active item through a control restart and, if that item ends before control returns, plays a designated, pre-staged fallback loop. It is not a second station write authority and must not accept operator edits or mutate the schedule.

The control process will publish a versioned, atomic playout plan to the worker, including the fallback asset reference and readiness state. On restart it will reconcile the worker's active plan and stream state before replacing them. The plan format, worker lease, and recovery handshake remain open in [session 002](architecture/sessions/002-feed-continuity.md). The worker must maintain a valid timed TS output while holding the feed; literal replay of an old packet dump is not the intended contract.

## Alternatives

- Separate authoritative station services from the outset: more isolated but requires distributed revision and write coordination before the first seam capture.
- File-first authoritative pipeline: reproducible fixtures but does not by itself provide a transactional live operator write path.
- Single process including feed sender with no independent lifetime: cannot satisfy the selected restart continuity requirement.

## Consequences

The first vertical slice can use local fixtures, but runtime writes have one owner. The feed-continuity worker is a data-plane exception to the single authoritative process, not a second control plane. A clean control restart must be tested while a feed is active. `dl-dac`, `dl-mux`, and `dl-mcp` remain placeholder crate names until module ownership is decided. No Oob write path is added.

## Evidence

Session choices are recorded in [session 001](architecture/sessions/001-station-runtime.md). Implementation evidence is pending: restart capture with continuous PID/PCR observations, active-plan reconciliation log, and Oob ingest result. Proposed architecture is not a verified wire claim.

## Open questions

How long may the worker hold a plan without control contact? How are clock and PCR continuity preserved across the switch to fallback and worker restarts? What atomic publication and acknowledgement format binds a plan revision to schedule/library revisions? These are the subject of session 002.
