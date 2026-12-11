# Session 005 — Oob merged proposals and Downlink issue disposition

- **State:** Cross-repo reconciliation; no seam amendment, capture verdict, gate disposition, or ADR acceptance
- **Date:** 2026-12-11
- **Downlink revision reviewed:** `01ab4ab7ac2ed1a56fe9b51d6ded505594f84586` ([PR #14](https://github.com/OnTheStruggleBus/downlink-project/pull/14))
- **Oob merged revision reviewed:** `09c835818f05ce1b67f3cc2e56261628167238ee` on `dev` ([PR #176](https://github.com/OnTheStruggleBus/oob-system/pull/176)); ADR-014, ADR-015, and the ADR-006 seam note remain **Proposed**.
- **Review basis:** Oob ADR-006, `docs/architecture/downlink-seam.md`, `docs/facts.yaml`, and `AGENTS.md` at the merged revision; Downlink [current seam](../seam-contract.md) and [session 004](004-adversarial-seam-recovery.md).

## Field-level reconciliation

Oob's merged ADR-006 and `docs/architecture/downlink-seam.md` have the same Git blobs as the earlier `cdaa0a1f9f4ccde7b188f79fc046ddc58c358f92` review (`21464ada…` and `2e80f697…`). The four existing contract descriptions did not change in this merge: program feed still has PAT plus PES/PCR without input PMT/CAT/SI and SD 480i codec pins; library and listings remain read-only through JSON/HTTPS, rsync, and FTP choices; the lineup/VCM/brand-skin mirror remains read-only HTTPS. Oob `docs/facts.yaml` still marks ADR-006 proposed and the no-input-PMT shape.

| New Oob proposal | Downlink position | Open disposition |
| --- | --- | --- |
| ADR-006 seam note proposes sentinel PMT PID `0x1FFA`, PAT program-number mapping, PAT/PCR intervals, parser windows, and binding/validator behavior. It preselects sentinel acceptance and complete-TS rejection. | [FEED-1](../../roadmap.md) and session 004 compare current no-PMT with complete PAT+PMT before choosing. Downlink's current binding has none of the new sentinel/window fields. | Joint input-shape decision and field-level amendment are needed after an observed bench verdict. The new note is proposed, not a measured contract. |
| ADR-014 proposes MP@HL 1080i and optional 720p with audio/caption/QAM parameters; its default defers 720p from v1. | HD-2 and HD-3 are separate held proofs, with 1080i first proposed. | Sponsor confirms v1/v2 order and later pins exact profiles; no HD ingest verdict exists. |
| ADR-015 proposes a standalone clear-QAM receiver as a secondary oracle while DCT remains primary. A standalone-only capture remains `hypothesized` under that proposal. | QAM-1 separates DCT and standalone proof recipes; Oob owns receiver-facing verdicts. | **Claim scope needs an owner decision.** A DCT remains the primary oracle for DCT behavior, but a named standalone receiver's own successful decode should be sufficient evidence for a claim limited to that model and fixture. It cannot by itself verify DCT behavior. ADR-015's current promotion rule does not express that distinction. |

The merged seam note's complete-fixture rejection conflicts with its own step 5: that step rejects a non-sentinel PAT **when no PMT arrives**, while the complete fixture includes a PMT. The [cross-repo review](https://github.com/OnTheStruggleBus/oob-system/pull/176#issuecomment-7629281570) also records circular Backlog-to-Ready criteria on Oob #175. Neither finding was fixed in the merged text. A merge of proposed documentation is not a wire verdict or ADR disposition.

## Downlink issue disposition

- [G0-1](https://github.com/OnTheStruggleBus/downlink-project/issues/6) remains open. This note records the merged-revision delta, but the proposed amendment for new program-feed fields and joint review remain outstanding. The other three logical contracts have no merge delta.
- [FEED-1](https://github.com/OnTheStruggleBus/downlink-project/issues/5) remains bench-planning ready. No A/C fixtures or Oob parser verdict exist; Oob [#175](https://github.com/OnTheStruggleBus/oob-system/issues/175) remains a separate Backlog bench item.
- [HD-1](https://github.com/OnTheStruggleBus/downlink-project/issues/25), [SEAM-HD-1](https://github.com/OnTheStruggleBus/downlink-project/issues/27), and [QAM-1](https://github.com/OnTheStruggleBus/downlink-project/issues/24) remain open. Oob's ADR proposals do not supply a Downlink profile matrix, reviewed seam amendment, or receiver capture.
- HD-2, HD-3, and other capture/build items remain held. Oob's docs-only merge supplies no implementation or wire evidence.

## Sponsor decision and next handoff

The actionable seam choice is **an Oob-specific sentinel/no-PMT input** versus **a complete PAT+PMT contribution TS**. Session 004 recommends the complete form for common analyzers and retired TS equipment, subject to FEED-1; Oob's merged note recommends the sentinel form. The near-term recommended owner direction is to keep FEED-1 a neutral comparison, repair the Oob note's internal rejection rule, and choose the production shape only after captures. Oob ADR-014 also needs an explicit 1080i/720p phase decision. For ADR-015, the recommended distinction is DCT-primary for DCT/plant claims and standalone-primary for a narrowly named standalone clear-QAM compatibility claim, with neither receiver verifying the other's behavior.

`dl-architect` and Oob architect reconcile the contract; `dl-qa` records independent analyzer and Oob verdicts; `dl-po` keeps acceptance criteria distinct; Oob PM applies its own gate rules. No Downlink issue is closed by Oob PR #176 alone.
