# Session 004 — Adversarial seam recovery and HD proof boundaries

- **State:** Architect proposal after [adversarial review](https://github.com/OnTheStruggleBus/downlink-project/pull/14#issuecomment-7625389143); no seam amendment, ADR acceptance, or gate disposition
- **Date:** 2026-12-11
- **Downlink revision reviewed:** `2621e3af875269c9f23d3b6102f75cd1586651c5`
- **Oob revision compared:** `cdaa0a1f9f4ccde7b188f79fc046ddc58c358f92` (proposed ADR-006, seam note, facts, AGENTS); reconcile against the actual Oob revision before integration
- **Scope:** Repair the technical dependency and evidence design for program feed, four logical wires, HD timing, and two receiver paths. The [current binding](../seam-contract.md) remains in force until both repos review any amendment.

## 1. Make PAT/PMT a fail-fast experiment

The current binding says the input carries a PAT pointing to a program-map PID while omitting the PMT. [ITU-T H.222.0](https://www.itu.int/rec/dologin_pub.asp?id=T-REC-H.222.0-201206-S%21%21PDF-E&lang=e&type=items#page=63) maps program numbers to component PIDs through the PMT. A standard decoder may therefore lack the information needed to discover video and audio in the current input. Oob's external binding supplies those PIDs, but no capture yet shows whether its planned ingest parser accepts this shape. Its PAT has no specified program number, PMT PID, version or repetition policy. Treat the present format as an **unverified Oob-specific contribution format**, not a general-purpose TS or direct hardware/receiver feed.

### FEED-1 experiment order

1. Generate a short self-authored SD 480i MPEG-2/AC-3 or MP2 source independent of Downlink's production builder. Record the generator and exact version, source hash, codec inspection, and a stable binding/PID map. This isolates seam feasibility from STR-1 implementation.
2. Build two packet-level fixtures with the same elementary streams and PCR: **C**, the current PAT-plus-PES/PCR shape without PMT; **A**, a complete PAT+PMT TS. Inspect both with an independent TS analyzer for 188-byte framing, PAT contents, PMT presence/absence, PID continuity, PCR/PTS and codec. Do not label C standards-conformant merely because it has 188-byte packets.
3. Send each only to the isolated Oob ingest fixture at pinned Oob/Downlink revisions. Capture packet source, binding, parser accept/reject and audit, and Oob's generated downstream PAT/PMT/PID result. Record a separate verdict for standard analyzer usability and Oob acceptance.
4. If C rejects, stop production builder work that assumes `ts_pat_plus_elementary_pids`. If C accepts but standard tools or retired TS hardware cannot use it, label it an Oob-only ingress and decide explicitly whether an additional standard input adapter is needed. A passing A test does not itself amend the binding.

| Candidate | Input shape | Oob downstream ownership | Trade-off / decision |
| --- | --- | --- | --- |
| **A — recommended for joint review** | Standard PAT+PMT contribution TS with PES/PCR | Oob validates then regenerates its own PAT/PMT/CAT/SI for receiver output | Works with common analyzers and TS hardware; requires a reviewed change to both seam documents and Oob parser/binding. |
| C — current proposal | PAT reference without PMT; PIDs supplied by binding | Oob generates all receiver-facing tables | Retains current text but is Oob-specific and needs parser behavior, PAT semantics, and hardware limits written down; bench verdict pending. |
| B — binding-only contribution | PES/PCR TS with no input PAT or PMT | Oob generates all receiver-facing tables | Removes the dangling PAT but is still Oob-specific and changes the current binding. Useful only if Oob explicitly supports it. |

The architect recommendation is **A**, subject to FEED-1 measurements and Oob review. It preserves Oob's ownership of the receiver-facing tables while giving Downlink and optional retired encoders a conventional contribution TS. Marshal should approve the contract delta only after both sides provide a field-level diff and the experiment verdict. No option is accepted here.

## 2. Count contracts separately from capture families

Oob ADR-006 enumerates **four logical contracts**. TS plus HTTPS, rsync and FTP are **four capture families**, but HTTPS/rsync/FTP each represent both library and listings, while the reverse mirror has its own read-only HTTPS evidence. The evidence matrix below is the minimum plan; a recipe suffices for G0, while an integration verdict requires the observed captures and Oob responses.

| Logical contract | Required G0 recipe | Later observed evidence |
| --- | --- | --- |
| Program feed, Downlink → Oob | SD self-authored fixture, input binding, TS/PID/PCR/codec inspection and Oob ingest verdict recipe | Input TS + analyzer report + Oob accept/reject/audit + downstream TS inspection; HD profiles get their own capture set. |
| Library, Downlink → Oob | JSON/HTTPS, file-drop/rsync, passive FTP fixtures and expected `item_id`/`library_etag` | Three transport transcripts, blob resolution, revision/atomicity cases, Oob consumer verdicts. |
| Listings, Downlink → Oob | The same three transport recipes with `channel_id`/`listings_etag` and a shared station revision | Three transport transcripts, mapping and mixed/stale revision cases, Oob consumer verdicts. |
| Lineup/VCM/brand-skin mirror, Oob → Downlink | Read-only `GET /lineup`, `/vcm`, `/brand-skin/slot` recipe and unavailable/stale response case | HTTPS responses and revision/map validation, recorded Downlink behavior; no cross-repo write. |

The reverse mirror is on-demand in Oob's proposed seam and is not an offline cache. The sponsor's last-seen/outage policy must say whether an in-memory last validated revision may be used during an outage, for how long, and when a changed mapping blocks playout. Do not infer permission for a durable offline mirror from Oob's R12 listings cache, which is a different wire.

## 3. Profile-stable HD timebase and continuity proposal

The first HD proof should use **1080i with 30000/1001 frames/s and 60000/1001 fields/s**, followed by a separate **720p with 60000/1001 frames/s** proof. These are proposed fixture targets, not the only era formats. TIME-1 should add independent expected-value conversions for both, including source timecode label mode, field order, exact frame count, schedule UTC, PTS/DTS on the 90 kHz timebase, PCR on the 27 MHz timebase, rounding, wrap and discontinuity handling. At 60000/1001 frames/s the nominal PTS step is a rational 1501.5 ticks, so integer timestamp generation needs a documented accumulation rule; 30000/1001 is 3003 ticks per frame. Drop-frame labels must not alter the underlying frame rate.

For the first HD continuity proof, prefer a **profile-stable channel**: stage the fallback derivative in the same video/audio profile as the active item and reject a plan that silently switches 1080i↔720p or HD↔SD. This narrows worker restart, item-end and neutral break-in tests to clock/PID continuity within one profile. A later profile-switch outcome should specify decoder reset signaling, downstream PMT/version updates, discontinuity behavior, operator alarm and return-to-program criteria across both Downlink and Oob. FEED-2/FEED-3 and HD-2 should record those as explicit acceptance states; a first 1080i success is not a 720p verdict.

## 4. Two receiver paths with separate budgets and verdicts

Downlink's contribution feed rate must be bounded by Oob's selected **receiver-facing** J.83 Annex B carrier mode and complete mux overhead. [ITU-T J.83](https://www.itu.int/rec/dologin_pub.asp?id=T-REC-J.83-199704-S%21%21PDF-E&lang=e&type=items#page=40) defines the cable modulation parameters; it does not license using a carrier rate as Downlink's encoder target. The joint profile matrix should name a measured upper bound for video, each audio stream, captions/data, downstream PSI/SI, null stuffing and a guard margin, plus PCR jitter and decoder-buffer checks at output. No numeric budget is asserted until the chosen adapter and fixture are measured.

| Path | Separate proof obligation | Oob ownership |
| --- | --- | --- |
| Early HD DCT | Named model/revision and firmware; Oob lineup/VCM and service mapping; HD video/audio decode and output observation; failure on unsupported format | Plant configuration, downstream PSI/SI, box-facing modulation and captures. |
| Standalone in-the-clear QAM | Named receiver, manual-tune/scan behavior, required service discovery tables/descriptors, 64/256-QAM mode, and independent display/audio observation | Complete clear receiver-facing TS, modulator/isolated RF path, and receiver verdict. |

A DCT ingest pass, a complete output TS, and a standalone tuner pass are three different claims. Oob [issue #174](https://github.com/OnTheStruggleBus/oob-system/issues/174) should be triaged by its PM/PO against Oob's own gate entry rules and split into design/ingest, output service, and receiver-verdict outcomes. This session does not schedule Oob build work or inherit any Oob gate status.

## Decisions and handoff

1. **Joint seam decision:** After FEED-1, should both sides adopt A (recommended), retain C as an explicitly Oob-only input, or choose B? Record the exact revisions and contract delta. Oob's proposed ADR-006 cannot be treated as accepted by implication.
2. **Sponsor bench targets:** Confirm first 1080i fixture, one early HD DCT, one standalone clear-QAM receiver and one retired source/encoder model. The PO should make each a separately observable acceptance target. The 720p fixture follows as its own proof.
3. **Sponsor outage/profile policy:** Decide whether an in-memory last-seen Oob mirror revision may permit continued playout during an outage, and whether first HD output is profile-stable as recommended. Formal ADR-001 disposition and worker outage threshold remain open.
4. **Oob PM/PO:** Fit Oob #174 to its independent gates and split its outcomes before any Oob dev claim. Downlink PM updates dependency order without inventing later local gates.

`dl-po` should turn these boundaries into board criteria; `dl-qa` should own the evidence matrix and independent expected-value calculations; `dl-dev-rf` should run FEED-1 only on the isolated bench; Oob architect reviews any seam amendment. No capture or Oob acceptance was produced by this session.
