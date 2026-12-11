# Session 003 — Architecture scope and dependency order

- **State:** Scoping input for the PO; no feature or gate authorization implied
- **Date:** 2026-12-11
- **Downlink revision reviewed:** `431081016aef77b7f5621ef12b2a613aae749fbd`
- **Oob revision reviewed:** `cdaa0a1f9f4ccde7b188f79fc046ddc58c358f92` (`adr/batch-downlink-dcii-scope-correction`); read ADR-006, `docs/architecture/downlink-seam.md`, `docs/facts.yaml`, and `AGENTS.md` at that revision
- **Inputs:** [ADR-000](../../ADR-000-bootstrap.md), [proposed ADR-001](../../ADR-001-station-runtime.md), [seam contract](../seam-contract.md), [sessions 001 and 002](README.md)

## Boundary check

Oob ADR-006 remains **proposed** at the reviewed revision. Its four flows, ownership, record fields, transport choices, codec pins, and Oob-side PSI/SI ownership are represented in Downlink's seam contract. No change to the documented contract was identified in this comparison. The bootstrap did not pin its Oob source SHA, so this check cannot prove that no Oob change occurred since the bootstrap read. Pin both revisions in each future cross-repo review and record any changed field or behavior explicitly before implementation.

The Oob document names future Downlink crates such as `dl-library` and `dl-schedule`; those names do **not** settle Downlink's crate boundaries. The three local crates remain placeholders. Oob's G0.5 state, workstreams, and Console scope do not authorize Downlink work or set its gate criteria.

## First slice: architectural dependencies

These are design and evidence dependencies, not approved milestones. The PO can split them into observable outcomes after sponsor scope is clear.

| Order | Design input or experiment | Required result before dependent implementation | Handoff |
| --- | --- | --- | --- |
| 1 | Reconcile the four-wire seam with Oob at pinned revisions; specify a capture plan | G0 review packet: contract diff, buildable workspace evidence, TS and three transport capture recipes | `dl-qa`, `dl-pm` |
| 2 | Define station identifiers, schedule/library revisions, and channel-to-virtual-channel mapping | One authoritative write transaction and a documented way to publish a consistent library/listings pair while Oob polls independently | `dl-dev-core` |
| 3 | Define the read-only lineup mirror client and loss-of-mirror behavior | Versioned read contract, mapping validation, and explicit behavior when mirror data is unavailable or stale | `dl-dev-core` |
| 4 | Define a one-channel, self-authored fixture and program-feed binding | Bench fixture, PID/PCR/codec inspection plan, and a test of whether Oob accepts input PAT without PMT | `dl-dev-rf`, `dl-qa`, Oob architect |
| 5 | Resolve session 002's worker protocol | Atomic plan publication and acknowledgement, independent worker lifetime, reconciliation after control restart, fallback staging, and alarm/lease policy | `dl-dev-core`, `dl-dev-rf` |
| 6 | Define one common library/listings snapshot and three transport representations | Versioned HTTPS/OpenAPI contract, atomic rsync and FTP manifest publication, blob references, and comparison of the same revision across transports | `dl-dev-core`, `dl-qa`, Oob architect |
| 7 | Integrate one schedule state through feed, metadata, and Oob consumer | Captures and verdicts under `lab/captures/`; Oob ingest/consumer response recorded separately from Downlink unit tests | `dl-qa`, Oob roles |

The initial vertical slice should be limited to one channel, one self-authored program item, a pre-staged fallback asset, and the minimum metadata needed to exercise the seam. Console, graphics, SDI/IP capture, and broader scheduling functions need their own owner-authorized scope and design notes.

## Design decisions that block downstream work

1. **Station continuity policy.** Marshal should disposition proposed ADR-001 and choose whether a worker may hold the last committed plan indefinitely or must alarm and enter a defined fail-safe after a bounded control outage. A bounded alarm can coexist with continued fallback playout; the precise threshold is an operations decision.
2. **Schedule and publication semantics.** Decide the authoritative storage and revision model, including whether library/listings ETags name whole snapshots and how Oob recognizes a consistent pair. Design this before committing storage schema or sideband manifests.
3. **Lineup mirror outage behavior.** Decide whether playout continues using a validated last-seen Oob revision when the read-only mirror is unavailable, and what change requires operator intervention. This must not become a Downlink write path into Oob.
4. **Input PAT without PMT.** Confirm the program-map reference and Oob ingest behavior with a TS capture and Oob review. The contract currently demands PAT but omits PMT; do not infer acceptance from a local TS writer test. Amend both seam documents if the capture requires a different input shape.
5. **Transport layout.** Agree with Oob on manifest names, atomic publish/read sequence, and artwork reference syntax before freezing file-drop or FTP interfaces. Keep FTP passive and anonymous only when selected by binding.

The first three choices need sponsor direction. The last two need a joint bench and contract review; their outcomes may return to Marshal if they materially change the agreed seam.

## Evidence and review path

Keep one fixture and its expected results with each actual capture under `lab/captures/`. The program-feed capture must report packet size, PAT contents, PID map, PES, codec inspection, PCR behavior through item end and control restart, and Oob ingest verdict. Record separate JSON/HTTPS, rsync, and passive anonymous FTP transcripts for the same logical library/listings revision. No such capture exists yet, so all behavior remains proposed.

`dl-qa` should review observed behavior and evidence; `dl-architect` should review boundary and document drift against the exact Downlink and Oob revisions. The PO receives this dependency map next to shape authorized outcomes and acceptance criteria. PM then checks gate fit and sequencing; neither role should mark a gate passed.
