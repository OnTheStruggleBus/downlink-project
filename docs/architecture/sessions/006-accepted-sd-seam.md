# Session 006 — Accepted Oob SD seam and remaining evidence

- **State:** Exact-revision Downlink reconciliation; no Downlink gate disposition or wire verdict
- **Date:** 2026-12-11
- **Oob revision:** `ff8bcfc348460ff82645f9113dacf54235e3aad6` on `dev`, merged via [PR #177](https://github.com/OnTheStruggleBus/oob-system/pull/177)
- **Downlink base reviewed:** `df3fbfe3875de16d550220edd2b3d9730563fb73` ([PR #14](https://github.com/OnTheStruggleBus/downlink-project/pull/14))
- **Inputs:** Oob ADR-006, ADR-006 PAT-without-PMT seam note, ADR-014, ADR-015, `docs/architecture/downlink-seam.md`, `docs/facts.yaml`, and `AGENTS.md` at the Oob revision; Downlink [seam](../seam-contract.md), [session 004](004-adversarial-seam-recovery.md), and [session 005](005-oob-merged-proposals.md).

## Owner determination now recorded on Oob `dev`

Marshal accepted ADR-006 and its SD-only seam note. The program-feed input remains 188-byte UDP/GigE TS with PAT and elementary PES PIDs/PCR but **no input PMT/CAT/SI**. The PAT `program_map_PID` is an unused sentinel, now default `0x1FF9`. The accepted note pins 5 s startup grace and 1 s steady-state PAT absence window and calls for the sentinel constant, parser, collision validators, and fixture pair to ship together under Oob [#175](https://github.com/OnTheStruggleBus/oob-system/issues/175). Oob owns downstream PAT/PMT/CAT/SI. This supersedes session 004's recommendation to select a complete PAT+PMT contribution TS for the initial binding; that format now requires a later explicit amendment.

The accepted design is **not yet observed behavior**: no fixture, parser implementation, TS capture, or Oob ingest verdict accompanied PR #177. Downlink [FEED-1](https://github.com/OnTheStruggleBus/downlink-project/issues/5) remains open for the positive sentinel fixture, complete-TS negative control, independent analyzer output, Oob audit/accept-reject, and downstream table inspection. The Oob note's stated negative fixture outcome still conflicts with its written step 5: the step rejects a non-sentinel PAT **when the PMT is absent**, while the complete-TS fixture includes a PMT. Oob #175 needs a corrected rejection branch or expected verdict before that negative test can pass. The mapping of a Downlink `virtual_channel_id` to the 16-bit PAT `program_number` also needs a field-level decision.

## HD and receiver status

ADR-014 and ADR-015 remain **Proposed** at the same Oob `dev` revision. The accepted SD seam does not admit 1080i or 720p. Downlink HD-1/SEAM-HD-1/HD-2/HD-3 stay open or held; a versioned HD profile and Oob codec-pin change need ADR-014 disposition and evidence. Oob's standalone clear-QAM secondary-oracle policy in ADR-015 is not accepted, and a named receiver verdict does not exist. The DCT-versus-standalone claim-scope question in session 005 remains open.

## Handoff and issue status

`dl-architect` should review the identifier-to-program-number mapping and any later HD amendment with Oob architect. `dl-dev-rf` and Oob #175 owner prepare the SD sentinel fixture and complete-TS negative control; `dl-qa` records independent analyzer and ingest verdicts. `dl-po` keeps HD and receiver acceptance separate. G0-1 can be reviewed against the accepted Oob revision, but no capture-dependent issue closes from the docs-only acceptance. G0 remains open until Marshal or an authorized collaborator dispositions it.
