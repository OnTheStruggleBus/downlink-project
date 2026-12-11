# PM gate and dependency fit — adversarial handoff

- **State:** PM review of a scoping draft; no gate, ADR, or wire disposition
- **Date:** 2026-12-11
- **Downlink base revision:** `2621e3af875269c9f23d3b6102f75cd1586651c5`; reviewed the uncommitted architect/PO corrections to [session 004](architecture/sessions/004-adversarial-seam-recovery.md), [roadmap](roadmap.md), and [board](board.md)
- **Oob contract revision checked:** `cdaa0a1f9f4ccde7b188f79fc046ddc58c358f92` (proposed ADR-006 and seam); Oob gate rules at the same revision. [Oob HD #174](https://github.com/OnTheStruggleBus/oob-system/issues/174) remains Backlog.

## Fit verdict

The corrected G0 packet now plans evidence for all four logical wires, including the reverse lineup mirror. G0 requires a **reviewed seam, buildable workspace, and validation plan**, not completed captures or a new HD receiver verdict. G0-1 and G0-2 are therefore scoping-ready; the capture and integrated verdict items remain later evidence work. Marshal or an authorized collaborator alone dispositions G0. Do not import Oob's G0.5 or G1 status into Downlink.

| Item | PM disposition for flow | Dependency or risk to carry |
| --- | --- | --- |
| G0-2 | Ready to prepare a recipe matrix | The matrix must include program TS, both sidebands over JSON/HTTPS, rsync and FTP, and the reverse mirror. Missing captures are pending, not failed G0 evidence. |
| FEED-1 | **Bench planning** can proceed; observed Oob verdict is held | Independent A/C fixtures and analyzer recipe can be prepared now. A real accept/reject verdict requires a named Oob program-feed parser/ingest fixture, an isolated bench and Oob PM gate-fit ruling. [Oob #175](https://github.com/OnTheStruggleBus/oob-system/issues/175) now tracks that bench handoff in Backlog; [Oob #121](https://github.com/OnTheStruggleBus/oob-system/issues/121) is library transport ingest, not that counterpart. Oob #174 has no assigned gate/entry fit yet. |
| STR-1 and SEAM-HD-1 | Design dependency | Do not freeze the production input shape or claim HD ingest until FEED-1 and a jointly reviewed seam amendment. A proposed complete PAT+PMT input is an architect recommendation, not current authority. |
| MIR-1 → INT-1 | Design ready, client/verdicted integration held | Sponsor outage policy and Oob read-only endpoint behavior are needed before MIR-1's stale/unavailable verdict. INT-1 must require MIR-1 evidence; the revised roadmap does. |
| FEED-3 → HD-2 → HD-3 | **Build hold needs explicit correction** | HD-2/HD-3 require control-restart and fallback captures. FEED-2 only designs the worker protocol; FEED-3 builds and proves the baseline worker. Add FEED-3 and MEDIA-2 to HD-2's holds, and make HD-3 inherit those through HD-2 or name them explicitly. If HD tasks instead own a second worker implementation, state that scope explicitly before build. |
| Oob receiver paths | Oob Backlog, not a Downlink ready item | Oob PM/PO should split or sub-issue HD ingest, downstream QAM service, early-HD DCT verdict and standalone clear-QAM verdict; classify each against Oob gate entry rules. Oob ADR-006 remains proposed. |

## Decision ledger and next handoff

1. **Architect + Oob counterpart:** Use [Oob #175](https://github.com/OnTheStruggleBus/oob-system/issues/175) to identify the parser/bench owner and gate fit before FEED-1 execution; return the A/C verdict and field-level contract options to Marshal. No capture exists yet.
2. **PO + scrum:** Correct HD-2/HD-3 build dependencies consistently in the roadmap, board and GitHub issue bodies; the issue bodies also need the roadmap's explicit sponsor-confirmation wording for fixture/order. Keep build holds in place.
3. **QA:** Prepare the G0 contract-by-transport recipe matrix and independent HD timestamp expectations. G0 evidence is a plan; later interoperability evidence requires observed captures under `lab/captures/`.
4. **Oob PM/PO:** Classify #174 under Oob's own gates and nominate the ingest bench and separate receiver outcomes. A Backlog label alone does not satisfy Oob entry criteria.
5. **Marshal:** Select the first named HD DCT, standalone receiver and retired source/encoder; decide profile-stable HD order and mirror outage policy after concrete proposals. ADR-001/outage threshold and any seam amendment still need formal disposition.

No later Downlink gate names or entry criteria are assigned by this review. G0 and both proposed seam decisions remain open.
