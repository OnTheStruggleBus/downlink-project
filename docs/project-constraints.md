# Downlink project constraints and home-lab experience

- **Status:** Working project constraints collected from owner direction and accepted repository boundaries; proposed experience guidance is not an ADR or feature authorization
- **Date:** 2026-12-18
- **Audience:** Product, architecture, development, QA, research, and future Oob/Downlink integrators

## Purpose

Downlink is a home-lab project for the pleasure of building and operating a small, convincing television station. It should feel rewarding to create channels, curate a library, schedule shows and bumpers, shape each channel's identity, and watch a self-authored feed work end to end. Historical broadcast practice supplies useful structure and texture; the project is not an attempt to recreate a commercial station or to require commercial broadcast facilities.

These constraints gather owner direction already present in [AGENTS.md](../AGENTS.md), [facts.yaml](facts.yaml), the [roadmap](roadmap.md), and the [station-side seam](architecture/seam-contract.md). They do not accept a new ADR, change a wire, authorize a Console, or pass a gate. The recommendations under “Experience guidance” remain product/design proposals until the PO and owner adopt them.

## Binding project constraints

| Constraint | What it means for Downlink |
| --- | --- |
| **Home-lab scope** | Design for a person or small group running a local station/headend lab. Do not imply commercial deployment readiness, service-provider support, an SLA, or a production broadcast certification. |
| **Closed and controlled plant** | Program-feed experiments stay on the isolated lab path. Oob owns RF output and plant controls. A Downlink fixture must not be routed to an on-air or uncontrolled plant. |
| **Self-authored or licensed material** | Demo and test assets, listings, logos, bumpers, promos, subscribers, and scenarios are self-authored or properly licensed. Do not commit broadcaster content, subscriber data, keys, firmware, box identifiers, or identifying captures. |
| **Local-first operation** | Station authority, media readiness, scheduling, playout decisions, and operation should work on the lab host/network without a required cloud account, cloud control plane, or telemetry service. Credentials remain references outside git. |
| **Five channels in version one** | Support one to five independently configured channels for the first product version, with separate branding, genre/template, schedule and bumpers, interruption schedule, and transcoding pipeline. Keep the model roster-driven; expansion needs an owner decision and measured capacity. |
| **The seam stays binding** | The current Oob input is 188-byte UDP/GigE MPEG-2 TS with the accepted PAT sentinel/no-PMT shape and SD codec pins. Downlink owns station scheduling and feed production; Oob owns plant output, downstream PSI/SI, QAM, and box-facing guide rendering. |
| **Plans and observations stay distinct** | A schedule or guide listing is planned intent. Worker acknowledgements, as-run records, Oob ingest, receiver behavior, and captures are separate observations. A preview, simulation, or local player is not a wire or hardware verdict. |
| **Honest fidelity labels** | Mark each interface/behavior as documented, proposed, simulated, implemented, or observed/verified with evidence. Label virtual devices, fixtures, stale data, and simulated failures as such. Never make an emulated event appear to be a physical plant observation. |
| **Accessible, affordable entry** | Prefer ordinary home-lab computers, local storage, common network file shares, and replaceable software/hardware adapters. Retired broadcast gear can be an optional experiment, not a prerequisite for making a channel. Exact supported hardware still needs named profiles and evidence. |

The [home-lab MPEG-2/DVB/media research](research/home-lab-mpeg2-dvb-and-media-pipeline.md) recommends read-only NFS and SMB/CIFS intake, local staging and QC, FFmpeg software encoding as the reproducible baseline, and optional verified hardware encoding. These are design recommendations until MEDIA-1 and related design decisions settle the interfaces and policies.

## Experience guidance: make the lab enjoyable to operate

1. **Make a channel feel like a creation.** Let a labber give channels distinct names, visual identities, genres, schedules, bumpers, and interruption plans. Templates can make a first channel quick to assemble; channel-local edits should remain visible and independent.
2. **Let users see the whole journey.** Make it easy to follow a media item from a network share through inspection, transcoding, staging, schedule placement, playout, and guide/listings publication. Show progress and explain blockers in ordinary language.
3. **Make previews and outputs satisfying.** Offer safe previews, a recognizable schedule grid, visible “now/next” state, a monitor view, and evidence that the feed is actually running. Keep the visual tone nostalgic if desired while retaining readable type, keyboard access, and truthful status.
4. **Support experiments that recover cleanly.** Let users try a schedule, channel look, bumper, or transcode profile in a draft or lab scenario, review the result, then commit deliberately. Provide clear reset/recovery paths and preserve the last known-good plan.
5. **Use stories and challenges as optional invitations.** A challenge may encourage the user to assemble a lineup, validate a fallback, or recover from a simulated media problem. It should teach the real system behavior and never gate ordinary operation behind score, streak, or reward mechanics.
6. **Preserve the hobbyist's choice.** Scenario prompts, progress summaries, sound cues, and achievements (if the PO later chooses them) should be local, optional, dismissible, and resettable. The ordinary station workflow must remain complete without them.

“Fun” is a first-class product aim, not permission to fake reliability, weaken safety controls, bypass approvals, or blur a simulation with on-air output. A satisfying experience comes from understandable cause and effect, visible progress, successful recovery, and the user's own channels playing as intended.

## Oob's scenario and gamification model

Oob's accepted [ADR-011 — Operator Layer](https://github.com/OnTheStruggleBus/oob-system/blob/3c4b5f3ceb7401aefa5048e0d7b6268b72128f4a/docs/ADR-011%20%E2%80%94%20Operator%20Layer.md) describes a hobbyist, playable, scriptable cable-headend experience. The review at that revision found these mechanics:

- **Scenario packs** establish a fictional operator identity, starting lineup, fictional households/box set, and scripted timeline beats.
- **Gameplay loops** reuse headend failure modes: a virtual box NVRAM failure, a partial VCM update requiring diagnosis/rollback, carrier degradation and re-hunt, and fictional subscriber tickets with operational resolution choices.
- **Operator Wall/history** presents plant and fleet status, upcoming scenario beats, tickets, and an append-only history ledger.
- **Downlink is an optional companion.** A scenario may reference a separate Downlink-shaped content pack (such as bumpers, promos, or listings); the Downlink labber imports that companion through Downlink. Oob scenario import does not write to Downlink.

This is scenario-based operational gameplay rather than a conventional reward economy. The reviewed material does not define points, badges, leaderboards, or engagement streaks. That distinction is useful: future Downlink connections can make the experience playful by creating scenarios, goals, and visible recovery evidence without inventing competitive scoring or rewards for destructive actions.

## Future Oob/Downlink experience framework

**State:** Proposed cross-project design frame. No shared API, schema, database, wire, or feature authorization is created here. Oob and Downlink retain separate control planes, stores, revisions, and approval policies.

| Experience layer | Oob contribution | Downlink contribution | Boundary |
| --- | --- | --- | --- |
| Fictional world | Operator identity, lineup template, fictional subscribers and box set | Station identity and up to five channel brands/genres; authored content and schedule | A scenario can coordinate the fictional setting, but each repository imports and owns its own configuration. Oob brand-skin and Downlink channel branding remain different concepts. |
| Scenario setup | Scenario pack, plant/box starting state, scripted failure beats | Optional content companion: media, bumpers, promos, channel templates, authored listings, and schedule seed | Packages can be linked by a stable scenario reference, but import/validation/commit happens separately on each side. No cross-repository transaction. |
| Live session | Box, lineup, carrier, SEM, guide, ticket, and plant observations | Channel schedule revision, media readiness, feed worker state, as-run facts, and program-feed capture | Display source, timestamp, revision, and evidence state for each observation. Do not collapse independent records into a new shared source of truth. |
| Challenge or task | Diagnose a simulated plant/box failure and recover through Oob-authorized operations | Build or repair a channel schedule, validate media/fallback, restore playout after an ingest or worker problem | Keep actions within the owning repository's existing runtime and policy. Use isolated lab fixtures and explicit simulated/observed labels. |
| Session recap | Operator Wall and Oob history events | Downlink schedule/as-run/evidence history | A future recap may correlate records by a scenario/session reference; each side remains authoritative for its own event and stores its own audit. |
| Completion/reward | Scenario objective state, if implemented in Oob | Optional local completion summary, if separately authorized | Prefer evidence-backed completion (“fallback observed on channel 2”) over points. Do not reward bypassing approval, hiding failure, transmitting RF, or maximizing uptime at the expense of truth. |

### Design rules for a future connection

1. **Pair packs, do not merge authority.** A future scenario may reference an Oob scenario pack and a Downlink content companion. Each has its own format version, compatibility requirements, validation, import action, and owner. A scenario reference is metadata, not permission to write into the other repository.
2. **Treat a scenario as a reproducible lab fixture.** It should declare its starting state, required content/device capabilities, timeline trigger model, expected observation, reset path, and whether each beat is simulated or requires a physical/receiver observation. Incompatible or missing companion assets block that side's setup visibly.
3. **Model tasks around real operations.** Candidate Downlink tasks include creating an independently branded channel, validating NFS/SMB media intake, building a schedule with bumpers, confirming a profile-ready fallback, recovering from a staged media-share outage, or reconciling planned schedule against as-run facts. These are design examples, not accepted roadmap work.
4. **Use evidence for completion.** An objective can report `ready`, `blocked`, `observed`, `verified`, or `incomplete` only when the underlying evidence supports it. A simulated event cannot complete an objective requiring a real feed capture or receiver verdict. Gate status remains outside game progress and can only be dispositioned through the project gate process.
5. **Keep challenge actions reversible and owned.** Draft content and schedule changes remain drafts until the user reviews and commits them through Downlink's authority. Oob plant/device actions remain Oob operations. Any destructive action retains its side's authorization, confirmation, and audit requirements.
6. **Make the play layer optional and local.** No cloud leaderboard, public profile, cross-lab comparison, behavioral telemetry, retention loop, forced streak, or game-only lockout is part of the proposed framework. The user can ignore or reset a scenario without losing station data.
7. **Coordinate identity without confusing brands.** A paired scenario may suggest an era, station premise, channel theme, and Oob operator persona. Downlink owns its channel brand assets; Oob owns its deployment brand-skin slot. Cross-project asset reuse must flow through existing reviewed library/brand references or a separately reviewed contract.

### Suggested rollout for future planning

- **Stage 0 — Companion files only:** Oob scenario packs and optional Downlink content packs remain separate local imports, consistent with ADR-011. No run-time coordination is required.
- **Stage 1 — Read-only context:** If separately authorized, show the other side's current read-only context through existing seam/read paths, with source revision and unavailable/stale state. Do not add write methods.
- **Stage 2 — Session correlation:** If the PO and both architects want a joint session recap, define a small versioned scenario/session reference and provenance rules for local events. Review the interface in both repositories before implementation.
- **Stage 3 — Optional actions:** Any cross-app challenge action still calls the owning side's local authority and its existing approval policy. A shared “start scenario” convenience may orchestrate separate confirmed actions, but cannot create an all-or-nothing cross-repository mutation unless both projects explicitly design and authorize that contract.

### Review and handoff

`dl-po` should decide whether Downlink needs any optional challenge/completion surface. `dl-architect` should review the pack and session boundaries with Oob's architect before any schema or API work. `dl-pm` should keep such work outside the current feed/seam critical path unless the owner schedules it. `dl-qa` owns evidence rules for challenges that claim actual playback or receiver behavior. No new Oob work was requested or performed by this proposal.

## Decision trace

- Current Downlink constraints: [AGENTS.md](../AGENTS.md), [facts.yaml](facts.yaml), [roadmap](roadmap.md), and [seam contract](architecture/seam-contract.md).
- Home-lab pipeline recommendations: [MPEG-2, DVB, and media pipeline research](research/home-lab-mpeg2-dvb-and-media-pipeline.md).
- Oob scenario/interconnection basis: [Oob ADR-011 at reviewed revision](https://github.com/OnTheStruggleBus/oob-system/blob/3c4b5f3ceb7401aefa5048e0d7b6268b72128f4a/docs/ADR-011%20%E2%80%94%20Operator%20Layer.md), especially its interaction-with-Downlink section; [Oob ADR-006 at reviewed revision](https://github.com/OnTheStruggleBus/oob-system/blob/3c4b5f3ceb7401aefa5048e0d7b6268b72128f4a/docs/ADR-006%20%E2%80%94%20Downlink%20Seam%20and%20Station%20Headend%20Split.md) defines the authority split.
