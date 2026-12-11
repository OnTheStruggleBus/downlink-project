# Session 002 — Program-feed continuity

- **State:** Open
- **Started:** 2026-12-10
- **Input:** [Proposed ADR-001](../../ADR-001-station-runtime.md) and the [seam contract](../seam-contract.md)

## Goal

Define how the last committed program feed remains valid while the authoritative station control process restarts, then how control resumes without duplicate or stale commands.

## Invariants

- A control-process restart does not interrupt the active program feed.
- The continuity worker cannot edit the schedule or become a second station authority.
- Output remains a timed TS with the configured PIDs and PCR; a saved packet dump alone is not a continuity plan.
- Oob still validates the feed at ingest and owns downstream PSI/SI.

## Decisions to make

| Decision | Candidate shape | Evidence needed |
| --- | --- | --- |
| Last feed at item end | Loop the last committed item, hold a dedicated fallback asset, or follow a previously committed short lookahead plan | On-air behavior requirement and timed-TS capture |
| Worker lifetime | Separate local process supervised independently from control, or downstream hold device with a documented control contract | Restart drill and failure injection |
| Plan handoff | Atomic versioned plan file plus acknowledgement, or local IPC with durable worker snapshot | Crash/restart trace; no torn revision |
| Stale-plan limit | Indefinite until intervention, or bounded lease with a defined fallback | Operator workflow and safety review |
| Recovery | Reconcile active item and plan revision before issuing new commands | Duplicate-command and continuity tests |

## Working recommendation

Start with an independently supervised local sender and a short durable lookahead plan. During a control restart, finish the active item and continue only the committed lookahead; if exhausted, loop a designated self-authored fallback asset. This avoids silently extending an arbitrary program forever. The exact hold behavior needs owner direction before an implementation ADR or feature issue is ready.

## Owner question

When the active item ends while the control process is still down, should Downlink **loop that item**, **play a designated fallback slate/loop** (working recommendation), or **continue a precommitted lookahead schedule**? The answer determines what “hold the last feed” means beyond the current item.
