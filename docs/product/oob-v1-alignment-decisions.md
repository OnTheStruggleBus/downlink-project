# Downlink–Oob v1 alignment: decision brief

- **Status:** Working brief for Marshal; recommendations are not decisions or a seam amendment.
- **Date:** 2026-12-27
- **Review source:** [Oob issue #234 architect/QA/PM review](https://github.com/OnTheStruggleBus/oob-system/issues/234#issuecomment-8122824719), Oob `9845ac9526c67b6a59efd4644a61bdc56c7696c2`; Downlink `2d34406ceb68cc77e3612c89d0dc62ee3bcb2b77`.
- **Prior direction:** Marshal accepted a self-authored FFV1/PCM Matroska intake fixture and coherent generations with distinct ETags as starting directions; exact profile and joint publication contract remain open. [Foundation options](../architecture/v1-foundation-options.md).
- **Authority:** The [SD seam](../architecture/seam-contract.md) remains the current design contract until explicitly reconciled. No G0 disposition, Oob feature approval, evidence verdict, or change in project scope is implied by this brief.

## Marshal's directions — 2026-12-27

Marshal answered the conversation's nine numbered questions. The numbering here follows that conversation, which groups mirror security and playout ownership differently from the table below:

- Accept rejecting a contribution PAT that points away from the agreed sentinel, including a PAT+PMT feed. This is owner direction for joint reconciliation; it does not change the seam until both projects update it.
- Allow an already-running channel to continue its last applied mapping through a mirror outage, alarm and expose staleness, and block new starts and mapping changes until the mirror returns. Restart, recovery and edge cases remain to be designed jointly.
- Retain authenticated HTTPS for the mirror; agree trust, paths and credentials-by-reference in design.
- **Playout ownership:** After reviewing the explanation, Marshal confirmed that Downlink schedules and plays its station channels and produces the live program feeds; Oob receives and distributes those feeds. Guide records are metadata, not commands for Oob to retrieve and play Downlink media. Local ad insertion and Oob behavior when a feed is lost remain separately defined. Oob owns changes to its issues.
- For PCR, follow the recommended process: architects and QA define the metric, method, basis and reproducible target before Marshal selects a number. The answer does not accept ±500 ns.
- Use Oob's proposed encoding specification as a proposed first SD derivative test target, with exact profile and outstanding media decisions for joint review.
- Authorize a Downlink architect subsession to draft joint contract changes for review; no implementation or unilateral seam amendment is authorized.
- Authorize Oob PO to shape the metadata reader, feed binding and brand-slot work, subject to Oob's process; no implementation or schedule is directed.
- Approve the proposed narrow, radio-free and box-free #175 exception, conditional on the rejection and PCR questions being resolved and #175's circular entry text being fixed; do not displace G0.5 bench work and name a developer when it starts. This owner direction needs recording and application on the Oob side.

Marshal subsequently approved the explained playout split and the remaining recommendations. The review recommendations and table below preserve the original decision proposals; this dated direction supersedes their earlier “open” labels where an answer is recorded. Remaining technical and bilateral approvals are still open.

## What we can continue now

Continue Downlink station and media design, G0 documentation, and independent fixture recipes. Refine the SD output target sheet and test matrix as proposals. A local fixture or parser result is not an Oob ingest verdict. Publication implementation, MIR-1 behavior, feed-shape freeze and Oob integration remain subject to their existing holds and the decisions below. The first source fixture is not the stream sent to Oob.

## Decisions for Marshal and joint follow-up

The following are recommendations for discussion, not dispositions. Oob retains its own gate and scope process; joint field details and any seam amendment need review in both projects.

| # | Owner question | Downlink working recommendation and consequence | Joint follow-up / status |
| --- | --- | --- | --- |
| 1 | **Should Oob reject a contribution feed whose PAT points away from the agreed sentinel, including one containing a PMT?** | Yes, for the current SD contract. Keep the sentinel-PAT/no-PMT positive case and test both wrong-PAT-with-PMT and wrong-PAT-without-PMT cases. Record PMT presence separately. A future alternative needs an explicit bilateral contract change. | Oob #175 and both architects must reconcile the rule and test expected results. **Open.** |
| 2 | **What PCR accuracy limit and measurement method apply at the Oob input?** | Do not adopt ±500 ns as a verified ingest requirement solely because the review recommends it. Ask the architects and QA to define the exact metric, measurement point and procedure, distinguish encoded PCR/clock behavior from arrival variation, cite applicable authority and establish a reproducible baseline. Marshal can then set an initial target or policy. | The review proposes ±500 ns in the file and recording network variation without a limit. Its standards basis and feasibility have not been verified. **Open; blocks a final PCR verdict.** |
| 3 | **If the Oob mirror is unavailable, should a running channel continue with its last applied mapping?** | Yes: let the already-running channel continue, show age and alarm, and block new starts and mapping changes until a validated mapping returns. Do not confuse a stored saved-but-unapplied lineup with the applied map. Reconciliation must explicitly address changed/removed channels and operator action. | A retained in-memory mapping may require a seam clarification; restart while the mirror is down, maximum staleness and actions on reconnect are still joint decisions. **Open.** |
| 4 | **Should the mirror retain HTTPS on the isolated lab network?** | Yes. Use authenticated, read-only access with TLS; Oob can propose a TLS front end. Define certificate trust and the exact resource/base paths jointly. | Reconcile Oob #27/#120 and the three seam resources; no credential values in git. **Open.** |
| 5 | **Should Oob's proposed encoding specification guide the first SD derivative?** | Yes, as a proposed test target, not an accepted seam expansion. Begin with the review's MPEG-2/MP2 target, then explicitly reconcile frame rate, interlace/field order, aspect, audio, GOP, bitrate, captions and loudness. Verify tool availability and inspect the derivative, not only the FFV1 source. | Oob's 720×480, 29.97 interlaced, top-field-first, 4:3 and 3.5 Mb/s values are proposals; confirm exact rational rate and measurement with both teams. AC-3 remains an accepted alternative within the existing seam; no box compatibility is implied. **Open.** |
| 6 | **Should Downlink remain the scheduler and source of the live program feed, with Oob receiving that feed rather than scheduling Downlink media files?** | Yes. Downlink owns its media, schedules, playout and fallback; Oob owns ingest, plant and downstream delivery. Guide data is metadata, not an alternate playout command. | Oob decides how to correct #121/#122; local ad insertion and SCTE-35 behavior are separately scoped and should not be silently decided here. **Open for explicit confirmation.** |
| 7 | **May the architects draft the joint generation and seam changes for your review?** | Yes, design and review only. Cover B1/B2/B4, publication B6–B10, and mirror B12–B15, with cross-transport examples and failure tests. | A draft or an accepted design direction does not authorize implementation or automatically amend either contract. **Open.** |
| 8 | **May Oob PO shape missing work for the metadata reader, feed binding and brand-slot endpoint?** | Recommend yes, as Oob planning only, with dependencies and ownership explicit. A reader that validates paired records would provide the Oob-side evidence Downlink eventually needs; this does not require a box-facing guide first. | Oob owns whether and how to scope these items. The review suggests the reader at G2 rather than G6; timing and gate fit are Oob decisions. **Open.** |
| 9 | **Should Oob #175's radio-free, box-free parser and fixture work be allowed before Oob G1 entry?** | Recommend a narrowly scoped exception only after #1 and #2 are resolved and #175's circular entry text is fixed. It should not displace Oob's G0.5 bench work, and Oob should identify an owner when scheduled. | This is an Oob scheduling/gate exception for Marshal to disposition, not a Downlink gate change or blanket approval to operate equipment. **Open.** |

## Questions for the two architects

These questions prepare a concrete contract for Marshal's review; none selects a new wire or accepted schema.

1. **Pairing and identity (B6–B8):** What exact immutable generation record and ordering rule can all three transports support? Does a listing need an optional `item_id` so Oob can resolve artwork and validate references, and how do absent IDs behave? How do the proposed per-record envelopes relate to the generation record? Define validator/ETag semantics without presuming HTTP ETags must be portable filenames.
2. **Atomicity and lifetime (B6, B8–B10):** How is the generation made visible only after its referenced data is complete on each actual server/filesystem? How are partial FTP/rsync transfers detected? What happens when independent bindings use different transports, a fetch is interrupted, a snapshot or artwork is missing, a reader starts empty, or the publisher stops? Compare Oob's proposed heartbeat and 48-hour/minimum-three retention with measured poll intervals and storage limits; these are not yet agreed values. State whether missing artwork may degrade display without blocking a valid metadata pair.
3. **Ordering and restore:** How are monotonic identity and rollback detected across clocks moving backward, backup restore, simultaneous publishers, and unavailable publication storage? Oob's date-based proposal needs an explicit recovery policy; do not assume timestamps always increase. Preserve the last verified pair and surface uncertainty until the rule is settled.
4. **Feed identifiers and bindings (B2, B4):** Define separately Downlink's internal channel ID, Oob's virtual-channel number, input PAT program number, listings channel ID and Oob's output program number. Test boundary values, invalid numbers and mappings without presupposing equality. Agree on the Oob-owned feed settings row, audio PID/codec cardinality, sentinel override, startup/PAT windows, revisions and its distribution. The suggested decimal representation and 1–65535 range remain proposals.
5. **Mirror (B12–B15):** Choose exact HTTPS base paths, auth, applied-versus-saved representation, source identity/revision and observation times. Define a coherent lineup/VCM read when state changes between requests; brand-slot state may have a separate revision. Decide source identity after restore, no-applied-lineup behavior, outage/restart and change reconciliation. No downstream client writes Oob's control plane.
6. **Evidence:** Agree named positive/negative feed files, an independent analyzer that handles sentinel feeds, a signed-off binding sheet and repeatable loop-join checks. Keep local TS inspection, Oob ingest verdict, Oob output inspection and named box/receiver observations distinct. Name owners for one- and five-channel Oob observations. Track the absence of parser/endpoints honestly.
7. **Clock and content:** Define clock synchronization and observed offset for guide timestamps, loop continuity, SD target profile, captions and loudness; decide what is measured and which values are requirements versus candidates. Do not import timing figures as established requirements without review.

## Suggested discussion order

1. Settle owner questions 1, 3, 4 and 6: input shape, outage behavior, transport security, and who plays media.
2. Direct the architects to produce the measured PCR proposal and SD target sheet for questions 2 and 5; decide on those after reviewing the evidence and tradeoffs.
3. Decide questions 7–9 on joint drafting, Oob work shaping and the narrow Oob #175 scheduling exception.
4. Have both sides return one field-level proposal with exact revisions, alternatives, expected failure behavior and an evidence plan. Only then seek a bilateral contract disposition; track implementation separately.

## Review handling and next handoff

The review also identifies stale historical descriptions in `docs/pm-gate-fit.md` and the Console communication note. Preserve historical revision context and add clearly dated supersession notes during reconciliation rather than changing the history silently. QA should extend the fixture matrix for missing/partial snapshots, stale publication, unmatched pairs, missing artwork, loop joins and failure to receive PAT, with expected results marked pending the contract decisions. Oob owns corrections to its issues and internal architecture.

**Next:** Marshal dispositions the questions; Downlink architect and Oob counterpart prepare a joint design at pinned revisions; QA develops independent expected results; PM updates dependency and gate-fit tracking. No user response is assumed by this document.
