# Session 002 — Program-feed continuity

- **State:** Fallback behavior chosen; worker protocol open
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
| Last feed at item end | **Play a designated fallback loop (selected)** | Timed-TS capture and restart drill |
| Worker lifetime | Separate local process supervised independently from control, or downstream hold device with a documented control contract | Restart drill and failure injection |
| Plan handoff | Atomic versioned plan file plus acknowledgement, or local IPC with durable worker snapshot | Crash/restart trace; no torn revision |
| Stale-plan limit | Indefinite until intervention, or bounded lease with a defined fallback | Operator workflow and safety review |
| Recovery | Reconcile active item and plan revision before issuing new commands | Duplicate-command and continuity tests |

## Session choice and working design

The user selected a **designated fallback loop** for the case where the active item ends while station control is still restarting. The sender continues the active item, then switches to a configured, self-authored fallback asset. The fallback asset must be available to the sender before the control process stops; its configuration and health must be validated before an on-air plan is committed. This is the intended behavior, pending a real stream capture and recovery drill.

## Remaining protocol questions

- How is the fallback asset staged and verified before a plan becomes active?
- Does the worker receive a durable plan file with an atomic revision swap, or an IPC message plus its own durable snapshot?
- How does the restarted control process reconcile the active item/fallback state before issuing a new plan?
- What maximum control outage duration, if any, triggers an operator alarm or a further fail-safe?
