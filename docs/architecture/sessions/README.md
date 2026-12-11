# Downlink architecture sessions

Session notes frame decisions before an ADR is proposed. A session records known constraints, options, evidence needed, and owner questions; it does not accept an ADR or pass a gate. The [station-side seam contract](../seam-contract.md) is the starting boundary.

| Session | Focus | State |
| --- | --- | --- |
| [001 — Station runtime and authority](001-station-runtime.md) | Station write path, scheduling, component boundaries, and first seam vertical slice | Open |

Candidate later topics, in dependency order: schedule model and revision semantics; library/ingest and codec normalization; program-feed timing and Master Control; sideband publication across HTTPS, file-drop, and FTP; station Console and graphics. These are session topics, **not assignments of ADR-001 through ADR-005**. The ADR sequence will follow actual decisions.
