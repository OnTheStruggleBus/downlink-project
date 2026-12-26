# Operator experience framework — future Oob/Downlink connection

- **Status:** Proposed product/architecture framework; no interface, schema, ADR, feature, or gate disposition
- **Date:** 2026-12-18
- **Basis:** [Project constraints and home-lab experience](../project-constraints.md) and Oob [ADR-011](https://github.com/OnTheStruggleBus/oob-system/blob/3c4b5f3ceb7401aefa5048e0d7b6268b72128f4a/docs/ADR-011%20%E2%80%94%20Operator%20Layer.md) at revision `3c4b5f3ceb7401aefa5048e0d7b6268b72128f4a`

## Purpose

Provide a reviewable direction for future shared lab scenarios and playful operator workflows across Oob and Downlink. This note defines experience layers and boundaries, not an implementation contract. Oob and Downlink remain separate authorities and repositories.

## Oob design review

Oob's accepted operator-layer direction is a hobbyist simulation/gameplay layer built around fictional operator identity, scenario packs, scripted events, operational degradation, fictional trouble tickets, an Operator Wall, and an append-only history ledger. The named gameplay loops are concrete operational exercises: NVRAM failure in a virtual box, a partial VCM update requiring diagnosis/rollback, carrier degradation with re-hunt, and a fictional subscriber ticket.

ADR-011 states that an Oob scenario pack may optionally reference a Downlink-shaped content pack such as bumpers, promos, or listings. Oob import does not write Downlink state; the labber imports the Downlink companion through Downlink separately. That is the clearest existing platform connection to extend.

The reviewed Oob model is scenario-driven, not a points/badges/leaderboard system. The framework therefore focuses on narrative setup, authentic tasks, observable operation, and truthful completion evidence. Conventional rewards may be considered only as an explicit PO decision, and they must never incentivize unsafe or misleading behavior.

## Experience model

```text
Oob scenario pack                         Downlink content companion
identity + fictional plant                channel templates + media
box/subscriber fixtures                     bumpers + promos + listings
scripted Oob events                         schedule + fallback + profile
          │                                             │
          └──── separately imported, locally validated ┘
                                │
                                ▼
                     optional lab session
                                │
       ┌────────────────────────┴────────────────────────┐
       ▼                                                 ▼
Oob-owned status/events                          Downlink-owned status/events
plant, boxes, guide                                schedule, playout, as-run
       └────── optional recap uses provenance references ┘
```

No cross-repository write or shared transaction is implied. A recap can later link local events by a scenario/session reference while each system retains its own revisions, audit, and event truth.

## Framework

| Layer | User-facing job | Evidence and ownership rule |
| --- | --- | --- |
| World and identity | Establish a fictional station/headend premise and era | Oob owns its operator identity and deployment brand skin; Downlink owns each channel's brand, genre, and schedule. A coordinated pack is not shared mutable identity. |
| Scenario setup | Seed a repeatable starting point, assets, channel lineups, and scripted beats | Oob and Downlink companions import independently. Each side validates its own requirements and reports missing/incompatible data. |
| Operational tasks | Give the labber a goal involving real system concepts: curate a channel, validate assets, diagnose a safe simulated failure, recover a fallback, or compare schedule and as-run | Tasks use the owning side's established operations and authority. Any scenario failure injection is labeled simulated and isolated. |
| Session observation | Show progress through media ingest, schedules, playout, feed, guide, and plant/box observations | Each event retains its source, revision, timestamp, and evidence level. Planned, simulated, observed, capture-verified, and unavailable states remain distinct. |
| Recap and learning | Explain what happened, what recovered, and which checks passed or remain blocked | Local append-only records remain authoritative. Cross-project recap is a derived view, never a replacement ledger. |
| Optional completion | Mark an objective complete or provide a personal completion summary | Completion derives from declared evidence. No public leaderboard, cloud account, forced streak, or reward that can bypass approval is part of this proposal. |

## Future companion manifest concepts

When product and both architects choose to proceed, a design can define companion metadata such as:

- scenario identifier and revision;
- references to Oob scenario and Downlink content companion, each with its own version and compatibility range;
- required channel count/profile, required media or device capability, and optional components;
- fictional starting premise and setup instructions;
- timeline trigger class (`wall_clock`, elapsed lab time, or explicit operator action);
- expected outcomes and the evidence needed to report them;
- reset/cleanup behavior and whether a step is simulated, local-observed, or capture-backed.

These are candidate fields for future review, not an accepted schema. Import is a draft/setup operation until the user separately commits that side's runtime configuration. Asset references must use existing approved library/brand flows; no pack may contain protected broadcaster content, credentials, keys, box identifiers, or subscriber information.

## Guardrails

1. Oob never writes Downlink schedule, library, or channel configuration. Downlink never writes Oob lineup/VCM, subscriber, box, plant, or RF control state.
2. An Oob scenario can carry a separate Downlink content companion, but each repository owns the import, validation, commit, and rollback of its own state.
3. Game framing does not weaken the Oob closed-plant rules, Downlink isolated-feed rules, authorizations, confirmations, or audit trail.
4. No real or simulated EAS signals, alert tones, or deceptive emergency graphics are part of ordinary scenario gameplay. Downlink's neutral program interruptions remain separately scoped.
5. A local preview, virtual box, player decode, or scenario-completion card is not a wire acceptance, gate pass, receiver verdict, or measured five-channel capacity result.
6. Use “simulated,” “observed,” and “verified” labels consistently. Never fabricate telemetry for an unavailable device or an unconnected subsystem.
7. Scenario and completion features remain optional, local, dismissible, and resettable. Do not add internet telemetry, competitive ranking, or game-only access restrictions without a separate owner decision.

## Recommended sequencing

1. **Keep companion content files independent.** Continue with the explicitly described Oob scenario plus separately imported Downlink content companion; do not introduce runtime synchronization.
2. **Add read-only context only if it solves a real workflow.** Reuse existing seam reads and label stale/unavailable results; do not create a new write path to make the panel feel integrated.
3. **Define paired-session correlation only after PO and both architects agree.** Write a field-level, revision-pinned design in both repositories before implementing identifiers, recap queries, or notifications.
4. **Authorize orchestration separately.** Any convenience “start scenario” flow must call each side's own authority and follow that side's policy. A cross-repository atomic mutation requires an explicit joint design and owner approval; it is not a default feature.

## Handoff

`dl-po` decides whether Downlink needs optional scenario tasks or completion summaries. `dl-architect` reviews any shared pack or event-correlation shape with Oob's architect. `dl-pm` keeps integration work outside feed/seam dependencies unless scheduled. `dl-qa` defines the evidence labels and checks for any actual-playout objective. Marshal and Oob's owner retain their independent scope and gate decisions.
