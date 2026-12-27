# V1 start — PM dependency review

- **Status:** Working handoff; no gate, ADR, product acceptance, or readiness disposition
- **Date:** 2026-12-26
- **Role:** `dl-pm`
- **Reviewed baseline:** Downlink `e34e5c32bcc5468b443076dc4713393eb8d240b2`, plus the uncommitted [v1 execution start](v1-execution-start.md). The working-tree note has no commit revision yet; its final review must identify the eventual exact revision.
- **Scope:** Existing [v1 MVP roadmap](v1-mvp-roadmap.md), [roadmap cards](../roadmap.md), and [board](../board.md). Oob integration is not reviewed anew in this session; the [station seam](../architecture/seam-contract.md) and [Oob synchronization note](../architecture/oob-dev-sync-2026-12-26.md) identify their respective Oob revisions.


**Subsequent owner direction:** Marshal accepted the architect’s findings on 2026-12-26; see [foundation options](../architecture/v1-foundation-options.md) for the selected source direction and remaining holds.

## Fit and immediate handoffs

The product plan's first media slice fits the authorized v1 sequence. The work can begin with design and evidence planning; its implementation is not ready. No completed capture, Oob acceptance, or five-channel capacity is inferred. G0 remains open: its packet needs a reviewed seam, buildable workspace and a four-wire validation plan, and only Marshal or an authorized collaborator dispositions it. Completed wire captures are not a G0 entry requirement.

| Handoff | Work now | Explicit dependency for next step |
| --- | --- | --- |
| `dl-architect` → `dl-qa`, `dl-pm` | G0-1: field-level comparison of the four flows, ownership and exact revisions; identify discrepancies for reconciliation. The newer Oob sync note does not itself revise the four-wire baseline. | A pinned comparison and explicit discrepancy handling feed G0 review; no new seam is accepted here. |
| `dl-qa` with `dl-dev-rf` and `dl-dev-core` → `dl-pm` | G0-2: collect the three workspace check outputs and create the fixture manifest and four-wire contract/transport recipes, including healthy and stale/unavailable reverse mirror cases. | Packet review and owner G0 disposition; actual captures stay pending until performed. |
| `dl-architect` → sponsor → `dl-dev-core`, `dl-qa` | MEDIA-1 and TRANSCODE-1: give the sponsor source-format options and define readiness/QC and the process boundary. Include bumper and interruption asset identity, profile and timing. | MEDIA-2 is held on MEDIA-1, source-format direction, and the TRANSCODE-1 design prerequisite. TRANSCODE-2 depends on MEDIA-1 and TRANSCODE-1; report named-build capability separately. |
| `dl-architect` → sponsor → `dl-dev-core` | ST-1 and CH-1: develop the roster and revision model and publication-consistency decision. | ST-2 is held on ST-1, MEDIA-2, and sponsor scope. CH-1 feed build is held on FEED-1, FEED-2, MIR-1 and ADR-001 disposition. |
| `dl-dev-rf` with Oob counterpart → `dl-qa`, `dl-architect` | FEED-1: prepare independently generated C/A fixtures and analysis recipe. Name the Oob parser, bench and Oob PM gate fit; reconcile the negative-control rule. | The observed verdict needs the named isolated bench and exact Oob revision. A contradictory positive result stops builder assumptions pending explicit contract reconciliation. |

The approved first media slice includes staging for the program item, fallback, bumpers, and interruption assets, with their QC and profile/timing validation. A first demo may be incremental, but a demo containing only an item and fallback does not complete MEDIA-2.

## Dependency watch

| Risk / owner | Consequence and next action |
| --- | --- |
| Source format and QC policy / sponsor, `dl-architect` | Media implementation cannot be handed off on an assumed source format. Architect should give Marshal a specific comparison and recommended first fixture. |
| Feed sentinel and program number / Oob counterpart, `dl-dev-rf`, `dl-architect` | Oob #175 negative-control wording and the identifier mapping remain unresolved. Prepare fixtures, do not freeze stream implementation or report an ingest verdict from a local test. |
| Publication consistency / sponsor, `dl-architect`, Oob counterpart | Independent library and listings polls may see different revisions. Choose ETag/snapshot behavior and jointly review wire details before publication implementation. |
| Continuity policy / sponsor, `dl-architect` | ADR-001 disposition, outage policy, TIME-1 and MCR-1 remain necessary inputs to FEED-2 and FEED-3. Preserve the documented full FEED-3 hold, including MEDIA-2, STR-1, UP-1 and FEED-1. |
| Readiness dependencies extend beyond first slice / `dl-pm`, `dl-qa` | BACKUP-2 still requires BACKUP-1, ST-1/ST-2, MEDIA-1 and applicable TPL-1 identity. NET-2, five-channel soak, and AGENT-2/3/4 keep their own roadmap dependencies and evidence requirements. The initial media demo cannot satisfy them. |
| Threshold text drift / `dl-po`, `dl-pm` | CH-2 in [roadmap](../roadmap.md#ch-2--demonstrate-multi-channel-station-feed-coverage) still says numeric soak thresholds remain to be defined, while the newer [v1 roadmap](v1-mvp-roadmap.md#po-outcome-monitored-wired-lan-udp-delivery) already sets proposed measurable v1 targets. Treat the explicit newer targets as the current PO direction, retain QA/architect measured-review process, and request a PO-owned correction to the older card before claiming consistency. |

## Evidence status and handoff

This session did not run the workspace checks or conduct wire experiments; QA must record fresh outputs and actual results against the candidate revision. `lab/captures/` was absent when checked in this workspace; absence is not a failed G0 test, and earlier capture status is not independently established for other environments. Four logical wire verdicts remain pending. The Oob upstream report is a separate fifth wire outside this G0/v1 scope.

**Next:** `dl-scrum` tracks claims against the board without changing readiness based on this note. `dl-qa` prepares G0-2; `dl-architect` prepares G0-1 and design/decision material; `dl-po` resolves the CH-2 wording drift. Marshal retains all owner decisions and gate disposition.
