# Downlink roadmap — PO scoping draft

- **State:** Scoping draft for Marshal; no gate disposition or new feature authorization implied
- **Date:** 2026-12-11
- **Inputs:** [ADR-000](ADR-000-bootstrap.md), [proposed ADR-001](ADR-001-station-runtime.md), [station seam](architecture/seam-contract.md), [proposed HD seam extension](architecture/hd-hardware-seam-proposal.md), [architect sessions 003](architecture/sessions/003-roadmap-scoping.md), [004](architecture/sessions/004-adversarial-seam-recovery.md), [005](architecture/sessions/005-oob-merged-proposals.md), and [006](architecture/sessions/006-accepted-sd-seam.md), [2001 station operations](research/2001-station-operations.md), and [HD/retired-hardware research](research/2001-2005-hd-hardware.md)
- **Source revisions:** Initial scoping: Downlink `431081016aef77b7f5621ef12b2a613aae749fbd`, Oob `cdaa0a1f9f4ccde7b188f79fc046ddc58c358f92` (proposed ADR-006). Session 005 reconciled Oob `09c835818f05ce1b67f3cc2e56261628167238ee`. Session 006 reconciles Oob `ff8bcfc348460ff82645f9113dacf54235e3aad6`, where the SD-only ADR-006 and sentinel seam note were accepted; HD and receiver policies remain proposed.

## Authorized outcome and planning limit

ADR-000 authorizes a buildable bootstrap and the G0 review of the seam, workspace, and a plan to validate four wires. Marshal previously selected one modular station process, feed continuity across its control restart, and a designated fallback loop at item end; [ADR-001](ADR-001-station-runtime.md) still awaits formal disposition. Marshal now selects a 2001–2005 SD/HD target, optional retired equipment in a closed lab, Downlink ownership of station-program interruption, and Oob ownership of cable-wide EAS plant behavior. This request authorizes scoping and board work, not an accepted HD wire profile, a Console, an Oob plant change, or a later gate.

The first proposed validation slice is **one channel, one self-authored item, one staged fallback asset, one authoritative schedule/library revision, a media-readiness path, a Master Control event/as-run path, a defined timebase, a monitored logical output, and four observed seam flows**. Its acceptance target is traceability of the same revision and actual playout event through media, station state, program feed, library/listings publication, and Oob's read-only lineup mirror. Downlink's station scope covers every configured channel; one channel is the first observed proof, not a station feed limit. Multi-channel scheduling, independent feed supervision, and cross-channel evidence need later design and captures. Wire behavior remains proposed until captured.

The owner also requests first-class **Model Context Protocol (MCP)** support so users can automate station work with agents. This is separate from the `dl-mcp` **Master Control** crate name. The product goal for this track is:

> An authorized station agent can inspect a channel's current plan and eligible staged media, prepare and validate a proposed schedule change against a named station revision, and present the result for operator approval before Downlink commits it. The agent can then report the committed revision and resulting playout/as-run status. Every operation uses Downlink's station authority and audit path; agents never write Oob state.

The first development increment is **read-only station discovery**: an MCP client can identify configured channels, inspect authoritative schedule/library revisions, and see media readiness and current plan/as-run state where those records exist. Responses identify their source revision and freshness. This increment makes no schedule or on-air changes. Drafting, validation, operator approval, commit, and outcome observation follow as separate increments. The PO workflow proposal requires approval for a specific validated draft and base revision; a revision change or edit requires review again. It recommends a separate approval for any immediate Master Control take. Sponsor disposition and the station transaction/worker interfaces are required before AGENT-3/4 build. The protocol version, transport, authentication, and enforcement mechanism remain design decisions. The [current MCP specification](https://modelcontextprotocol.io/specification/2026-07-28) is a research input, not an adopted Downlink wire contract.

**Agent-track success condition:** an operator can use an authorized client to discover current station state, prepare a change, understand validation failures, approve one specific revision-checked change, and later determine whether it committed and reached the worker. QA verifies each boundary with client transcripts, including stale revisions, denied actions, duplicate retries, and uncertain outcomes. The AGENT-1–4 stories below stage this outcome; AGENT-2 is the first build candidate after AGENT-1 and the authoritative read models are ready.

## Sequence and handoffs

| Stage | Observable outcome | Work that can proceed | Hold before dependent build |
| --- | --- | --- | --- |
| G0 preparation | Review packet links the reconciled seam, build checks, and a recipe for each of the four logical wires, including each library/listings transport and the reverse mirror | G0-1, G0-2 | Marshal or authorized collaborator alone dispositions G0 |
| Station model | One schedule/library authority and versioned, consistent publication contract | ST-1, ST-2 design | Sponsor chooses revision and storage semantics; architect reviews cross-repo shape |
| Media and timebase | A clip is inspected and staged before it can be scheduled; UTC, source timecode, frame position, and PCR/PTS/DTS have explicit conversions | MEDIA-1, TIME-1, then MEDIA-2 | Sponsor selects first source format; architect reviews timebase contract |
| Master Control and output | A one-channel air event can be cued, taken, logged, and monitored at the program-output handoff | MCR-1, UP-1 | Sponsor selects minimum Master Control and uplink fidelity; no physical RF implied |
| One-channel bench | Independent fixtures verify the accepted SD no-PMT sentinel (`0x1FF9`) and a complete PAT+PMT negative control against Oob ingest | FEED-1 bench | Stop builder work if the accepted fixture rejects; resolve the negative-control rejection rule in Oob #175 before claiming conformance |
| Stream construction and continuity | Stream clocks/PIDs/pacing are designed; control restarts while the worker emits a timed active item or staged fallback | STR-1, FEED-2 design, then FEED-3 build | TIME-1 and MCR-1 before stream/worker design; ADR-001 disposition and outage/alarm policy before build |
| Sidebands | The same library/listings revision is read through HTTPS, rsync, and passive FTP | PUB-1 design, then PUB-2 build | Joint Oob agreement on manifests, blob references, and atomic reads |
| Integrated evidence | QA traces one station revision through all four logical wires and each selected sideband transport | INT-1 | MIR-1 plus TS and library/listings evidence required; never infer Oob or box acceptance from local tests |
| SD/HD profile extension | Joint Downlink/Oob profile matrix and binding revision permit explicit HD acceptance or rejection | HD-1, SEAM-HD-1, HD-2, HD-3, Oob counterpart | Existing Oob SD-only pin remains until joint contract review; separate 1080i and 720p verdicts |
| Retired hardware and clear QAM | Named adapters and isolated receiver paths have model-specific fixtures and verdicts | HW-1, HW-2, QAM-1, Oob counterpart | No generic hardware or receiver acceptance claim; Oob owns QAM/RF |

Later gate names, entry criteria, and dates remain open for a Downlink PM proposal and sponsor decision. The ordering above is a dependency plan, not a gate sequence.

## Research-led priority change

The [period research](research/2001-station-operations.md) makes media readiness, Master Control event state, frame/timecode semantics, stream construction, and the monitored output handoff part of the **first-slice design**, ahead of broad sideband or Console work. MEDIA-1, TIME-1, MCR-1, and UP-1 can be claimed for design now; STR-1 follows TIME-1 and the FEED-1 verdict. MEDIA-2 is the first media implementation task and is held on MEDIA-1 and the source-format decision. FEED-3 must consume the timebase, stream, Master Control, and uplink contracts; its existing capture criteria remain mandatory. The first slice still uses self-authored media and the isolated lab path.

The requested **later program-interruption capability** adds a break-in design track after the first one-channel Master Control model. MCR-2 defines graphics/audio priority, triggering, and clean return to program; MCR-3 is a held lab implementation using neutral self-authored content. EAS-1 separately researches a named hardware adapter and the Downlink/Oob ownership boundary. These items do not authorize real EAS signals, hardware attachment, or cable-wide alerting in the first slice.

**SD and HD are both product targets.** The first capture continues against the current SD 480i seam; HD design and media readiness proceed in parallel. HD feed implementation waits for a jointly reviewed versioned Oob ingest profile. Early HD DCT and standalone clear-QAM receiver tests require separate downstream captures. Optional retired gear attaches through named source/control or output adapters, each with its own timing and fault profile. The [research note](research/2001-2005-hd-hardware.md) and [seam proposal](architecture/hd-hardware-seam-proposal.md) state the evidence and boundary.

The [adversarial recovery session](architecture/sessions/004-adversarial-seam-recovery.md) makes FEED-1 a **fail-fast experiment** before a production stream shape is frozen. It also distinguishes four logical wires from four capture families: library and listings each need their three selected transport verdicts, and the read-only Oob lineup mirror needs its own transcript. The first HD proof is proposed as profile-stable 1080i, with a separate 720p proof. Oob's DCT and standalone clear-QAM verdicts remain independent outcomes.

## Board-ready work

Each item needs a PR that names scope, gate, governing design, checks, wire evidence where applicable, and known gaps. QA reviews evidence and architect reviews boundary drift against exact revisions. The PO accepts an implementation only against its recorded revision and criteria; Marshal or an authorized collaborator handles merge and gate disposition.

### G0-1 — Reconcile and pin the four-wire contract

- **Owner / handoff:** `dl-architect` → `dl-qa`, `dl-pm`; **ready for design work now**.
- **Done when:** A review note names both repository SHAs, compares each of the four flows and ownership rules field by field, records any discrepancy or explicitly records none, and links a proposed contract amendment for every discrepancy. It records Oob ADR-006 and the SD seam note as accepted at `ff8bcfc348460ff82645f9113dacf54235e3aad6`, with ADR-014/015 still proposed. No wire acceptance claim is made.

### G0-2 — Prepare the reproducible G0 evidence packet

- **Owner / handoff:** `dl-qa` with `dl-dev-rf` for TS recipe and `dl-dev-core` for transport recipes → `dl-pm`; **ready now**.
- **Done when:** The packet contains outputs of `cargo fmt --check`, `cargo check --workspace`, and `cargo test --workspace`; a self-authored fixture manifest; and a contract-by-transport matrix with commands and expected inspection fields for program TS/PID/PCR/codec, **library and listings separately** through JSON/HTTPS, rsync, and passive anonymous FTP, and read-only `GET /lineup`, `/vcm`, and `/brand-skin/slot` including stale/unavailable responses. It names the intended `lab/captures/` layout. Missing captures are marked pending, not passing. No signal is routed outside the isolated lab path.

### ST-1 — Decide station identifiers and publication revisions

- **Owner / handoff:** `dl-architect` → sponsor decision → `dl-dev-core`; **design ready, implementation held**.
- **Done when:** A design note defines stable item, program, and channel identifiers; separates Downlink's configured roster from Oob's read-only lineup/VCM mapping; defines the authoritative query boundary and committed schedule/library snapshot with a revision vector; specifies the explicit program-to-item relationship; and defines absent, empty, unavailable, and freshness semantics. It also recommends whether public ETags identify whole snapshots or manifests, how independently polled library/listings pair, and stale/partial revision behavior. It lists alternatives and a sponsor decision request before storage schema or cross-repo interface is committed. The proposed model is in [station plan foundation](architecture/station-plan-foundation.md#proposed-authoritative-read-models); it remains unaccepted.

### ST-2 — Implement one authoritative fixture-backed station state

- **Owner / handoff:** `dl-dev-core` → `dl-qa`; **held on ST-1, MEDIA-2, and sponsor scope**.
- **Done when:** One ready-to-air self-authored item and one channel schedule are imported through the chosen Downlink write path; reads return stable identifiers and revision values from a committed state; an interrupted update cannot expose a mixed library/listings pair; tests cover revision replacement and rejection of invalid or unready media references. Code and docs agree on crate ownership without treating bootstrap crate names as final.

### TPL-1 — Define reusable channel-template semantics

- **Owner / handoff:** `dl-po` criteria → `dl-architect` design → sponsor direction, `dl-dev-core`; **ready for design, build held on ST-1 and MEDIA-1**.
- **Done when:** A design note separates a reusable programming template from a channel's committed schedule and immediate playout plan; names editable defaults, per-channel overrides, template identity/version, provenance, ownership, and how updates affect existing instances. It defines validation for missing or unready assets and keeps genre labels extensible without treating Mystery, Reality, or Cartoons as an exhaustive taxonomy. It identifies any sideband effect for joint review before implementation.

### TPL-2 — Specify an expandable starter-template catalog

- **Owner / handoff:** `dl-po` → sponsor catalog choice → `dl-architect`, `dl-dev-core`; **scoping ready, catalog build held on TPL-1 and self-authored media availability**.
- **Done when:** A reviewed first catalog contains distinct, understandable bases for Mystery, Reality, and Cartoons plus an explicit extension method for other genres. Each base states its programming intent and editable defaults without pretending that a genre label supplies licensed media or a complete schedule. QA can trace every referenced demo item and fallback to self-authored or licensed staged assets; no empty base is described as ready to air.

### TPL-3 — Customize a template for a channel

- **Owner / handoff:** `dl-dev-core` → `dl-qa`; **build held on TPL-1, ST-2, MEDIA-2, and sponsor-approved editing scope**.
- **Done when:** A fixture starts from a reviewed base, applies channel-local overrides without mutating the template or another channel, records the selected template version and override values, and produces a committed schedule/plan only when all selected assets are ready and revision checks pass. Tests cover unchanged defaults, independent overrides on two channels, stale-template handling, and invalid fallback rejection. An operator UI is not implied by this story.

### CH-1 — Define coverage of every configured station channel

- **Owner / handoff:** `dl-architect` → sponsor scope and `dl-pm` dependency review → `dl-dev-core`, `dl-dev-rf`, `dl-qa`; **design ready, feed build held on FEED-1, FEED-2, MIR-1, and ADR-001 disposition**.
- **Done when:** A design note identifies the authoritative configured-channel roster and its reconciliation with Oob's read-only lineup; specifies one valid schedule/plan and output binding per active channel, distinct per-channel event/health state, missing or extra channel handling, and how a control restart affects multiple independent feeds. It states which failures isolate one channel and which require station-level action, without creating an Oob write path.

### CH-2 — Demonstrate multi-channel station feed coverage

- **Owner / handoff:** `dl-dev-core` with `dl-dev-rf` → `dl-qa`, `dl-architect`; **build and evidence held on CH-1, ST-2, MEDIA-2, FEED-3, MIR-1, and the applicable per-channel seam bindings**.
- **Done when:** A fixture with at least two configured channels shows distinct schedules, template-based or direct plans, staged fallbacks, independent Master Control events, and monitored outputs. A missing plan or unavailable asset blocks that channel's activation without silently removing it from the roster. Reproducible per-channel TS/PID/PCR/codec captures and Oob ingest verdicts establish only the tested channel bindings; the report inventories every configured channel and marks each observed or pending. Passing this fixture alone does not establish arbitrary-channel capacity or receiver acceptance.

### AGENT-1 — Define the station agent access contract

- **Owner / handoff:** `dl-po` outcomes → `dl-architect` design → sponsor access-policy decision, `dl-pm`; **PO workflow proposal ready; full access design in progress; implementation held**.
- **Done when:** A design note incorporates the PO's one-channel workflow and sponsor disposition of its approval boundary; separates discover/read, draft/validate, and commit/operate authority; and maps each operation to the same station-owned service rules used by human operators. It defines resource/tool inventory, actor identity, revision preconditions, separate read-access and write/commit audit events, error and retry behavior, and explicit boundaries around on-air changes. The architect recommends protocol version, transport, authentication, and enforcement after reviewing the [MCP specification](https://modelcontextprotocol.io/specification/2026-07-28). It does not reinterpret `dl-mcp` as the protocol server or add an Oob write path.

### AGENT-2 — Discover station state through MCP

- **Owner / handoff:** `dl-dev-core` → `dl-qa`; **build held on AGENT-1, ST-1/ST-2 authoritative roster and schedule/library reads, and MEDIA-1/MEDIA-2 readiness evidence**.
- **Done when:** An MCP client discovers read-only capabilities and inspects the configured channel roster, committed schedule/library revision identifiers, and media readiness from authoritative sources. Template definitions appear only after TPL-1 defines their identity/version and source. Plan, worker, and as-run resources are optional extensions and remain absent/unavailable until MCR-1/FEED-2 define their authority and timestamps; an exposed plan includes its `validated_against` vector and derived `validation_status`, without issuing worker commands. Authoritative present/absent results include source revisions and source-observation time; unavailable results include request time and a reason without fabricated source metadata. All results expose freshness and distinguish absent records from present empty collections and unavailable sources. QA verifies each read produces a minimal actor/client/resource/target/outcome audit event with available source revision, without storing response content. No protected media or credentials are exposed. Two independent client transcripts at an exact Downlink revision verify behavior; no feed or Oob acceptance is inferred.

### AGENT-3 — Draft and validate station changes through MCP

- **Owner / handoff:** `dl-dev-core` → `dl-qa`, `dl-architect`; **build held on AGENT-1, TPL-1, ST-2, MEDIA-2, and sponsor editing scope**.
- **Done when:** An authorized client can create a channel-template or schedule draft, apply channel-local overrides, and receive a validation result before commit. Validation reports missing or unready media, stale revisions, conflicting edits, and invalid fallback distinctly; a failed draft or validation leaves committed schedule/library state and the active worker plan unchanged. Tests prove one channel's draft does not mutate a shared template or another channel. Drafts carry actor and base-revision provenance and expire or are reconciled by a documented rule.

### AGENT-4 — Commit and observe authorized station changes through MCP

- **Owner / handoff:** `dl-dev-core` → `dl-qa`, `dl-architect`; **build and evidence held on AGENT-1–3, station transaction design, MCR-1, FEED-2, and sponsor authorization policy**.
- **Done when:** A suitably authorized client can commit a validated draft through the single station write authority with an expected revision and an idempotent request identity; duplicate retries do not create duplicate writes or takes. The result reports committed revision, per-channel plan/worker acknowledgement or pending state, and a queryable actor/action/outcome record. Unauthorized, stale, or rejected requests make no on-air change. Restart and timeout fixtures show whether a request committed and how the client safely reconciles an uncertain outcome. Agent automation cannot write Oob's lineup, VCM, plant, or RF control plane.

### MEDIA-1 — Define media intake, QC, and ready-to-air states

- **Owner / handoff:** `dl-architect` → sponsor source-format direction → `dl-dev-core`, `dl-qa`; **design ready**.
- **Done when:** A design note separates immutable source from playout derivative, defines provenance/hash, exact frame duration, source timecode/cadence, audio/video technical metadata, QC verdict, readiness and fallback staging, and names the first self-authored source format. A library record alone cannot mark an unverified asset ready. No new Oob record field is assumed.

### MEDIA-2 — Ingest and stage one self-authored item and fallback

- **Owner / handoff:** `dl-dev-core` → `dl-qa`; **held on MEDIA-1 and source-format direction**.
- **Done when:** Import records source hash/provenance and technical metadata, creates or validates a seam-conforming derivative, rejects incomplete or unsupported media, and stages both item and fallback before a playout plan can commit. A reproducible fixture shows QC pass and fail paths, exact frame duration, and no partial ready state.

### TIME-1 — Define station timebase and timecode conversions

- **Owner / handoff:** `dl-architect` → `dl-dev-core`, `dl-dev-rf`, `dl-qa`; **design ready**.
- **Done when:** A design note distinguishes UTC schedule instants, source timecode labels/rate/drop-frame mode, exact frame counts and fields, and MPEG PCR/PTS/DTS; specifies conversion/rounding, in/out points, day rollover, timestamp wrap, restart and fallback discontinuity policy; and gives independent expected-value examples for 30000/1001-frame/s 480i and 1080i and 60000/1001-frame/s 720p. It defines integer timestamp accumulation for fractional ticks and makes field order explicit.

### MCR-1 — Define the one-channel Master Control event model

- **Owner / handoff:** `dl-architect` → sponsor minimum-operations direction → `dl-dev-core`, `dl-qa`; **design ready**.
- **Done when:** A design note defines planned/cued/taken/completed/failed/fallback event states, source selection and manual-take authority, worker acknowledgements, operator alarms, output monitoring, and immutable as-run UTC/frame facts. It reserves a future authorized interruption event without specifying EAS hardware behavior. It identifies which functions must exist before a Console UI and how a control restart reconciles the active event.

### MCR-2 — Define graphics and audio program break-in

- **Owner / handoff:** `dl-architect` → `dl-po` acceptance criteria → `dl-dev-core`, `dl-qa`; **design dependency after MCR-1 and TIME-1**.
- **Done when:** A design note defines authorized trigger source, priority over scheduled program and fallback, frame-accurate start/end, graphic layer, sound replacement or mix, output monitoring, operator acknowledgement, as-run event, and deterministic return to program. It separates neutral station break-ins from EAS signaling and names the Oob seam impact, if any.

### MCR-3 — Demonstrate a neutral lab program interruption

- **Owner / handoff:** `dl-dev-core` with `dl-dev-rf` → `dl-qa`; **future build hold on MCR-2, FEED-3, and sponsor scope**.
- **Done when:** An authorized lab trigger interrupts one self-authored program with unmistakably non-EAS graphics and sound, logs actual frame/UTC boundaries and operator action, preserves a valid timed TS, and returns to the correct program/fallback state. Capture includes visible and audible result, PID/PCR inspection, and Oob ingest verdict. The isolated path carries no real or simulated EAS code or Attention Signal.

### EAS-1 — Specify a future EAS hardware boundary

- **Owner / handoff:** `dl-expert` research → `dl-architect` design with Oob counterpart → sponsor direction, `dl-qa`; **future design hold on named hardware and ownership decision**.
- **Done when:** A design note records the selected encoder/decoder model and exact relay, serial, audio, and video interfaces; distinguishes station-channel insertion from cable-wide Oob alerting; defines priority, health, fail-safe, event logging, and authorized lab-test boundaries; and identifies the operator/legal review needed before hardware output is connected. No EAS tones, codes, or imitations are included in ordinary fixtures.

### HD-1 — Define SD/HD media and transport profiles

- **Owner / handoff:** `dl-architect` with `dl-expert` → `dl-po`, Oob architect, `dl-dev-rf`; **ready for design**.
- **Done when:** A profile matrix records the current 480i SD pin and proposed 1080i/720p MPEG-2 HD profiles, exact frame rates, field order, aspect/colorimetry, audio and caption handling, source timecode conversion, derivative QC, TS clocks/PIDs, unsupported-profile rejection, and program-rate limits. It separates Downlink contribution rate from Oob's receiver-facing carrier budget, including audio, tables, stuffing and guard margin. The first self-authored 1080i fixture and separate DCT/standalone receiver candidates are nominated. The matrix distinguishes proposals from measured facts.

### SEAM-HD-1 — Reconcile versioned HD ingest with Oob

- **Owner / handoff:** `dl-architect` with Oob counterpart → sponsor review, `dl-dev-rf`, `dl-qa`; **design dependency on HD-1 and FEED-1**.
- **Done when:** Both repositories have a reviewed field-level amendment to the current SD-only binding, covering the FEED-1 input-shape verdict, profile identity/capability, HD accept/reject, transitions, downstream table ownership, contribution/output rate budgets and capture recipes. The exact Oob and Downlink revisions are named. No HD implementation claims acceptance before an Oob ingest verdict; receiver-facing acceptance is a separate Oob verdict.

### HD-2 — Build and capture a profile-stable 1080i station program feed

- **Owner / handoff:** `dl-dev-core` for media staging and `dl-dev-rf` for TS output → `dl-qa`, Oob ingest counterpart; **build hold on HD-1, SEAM-HD-1, MEDIA-2, TIME-1, STR-1, FEED-2, FEED-3, sponsor confirmation of the first HD fixture, and that self-authored fixture**.
- **Done when:** A self-authored 1080i 30000/1001-frame/s asset passes media QC and stages with a fallback in the **same accepted video/audio profile**; a plan that silently switches to SD or 720p is rejected. The emitted 188-byte TS has inspected PES/codec, PIDs, continuity, PCR/PTS, pacing, item-end/fallback and control-restart behavior. Oob's ingest accept/reject verdict is recorded at named revisions. This is a 1080i feed verdict only; DCT and standalone receiver verdicts are separate Oob evidence.

### HD-3 — Build and capture a profile-stable 720p station program feed

- **Owner / handoff:** `dl-dev-core` for media staging and `dl-dev-rf` for TS output → `dl-qa`, Oob ingest counterpart; **build hold on HD-1, SEAM-HD-1, MEDIA-2, TIME-1, FEED-2, FEED-3, HD-2, sponsor confirmation of the HD proof order, and a self-authored 720p fixture**.
- **Done when:** A self-authored 720p 60000/1001-frame/s asset and same-profile fallback pass media QC; independent expected-value calculations cover fractional 90 kHz PTS steps and 27 MHz PCR mapping. Captures show timed TS/PID continuity, item-end fallback and control restart, Oob ingest verdict, and unsupported-profile rejection at exact revisions. A 1080i verdict does not satisfy this item or imply receiver acceptance.

### HW-1 — Inventory retired hardware and adapter boundaries

- **Owner / handoff:** `dl-expert` → `dl-architect`, `dl-po`, Oob counterpart; **ready for scoping**.
- **Done when:** A device-class matrix covers deck/RS-422, SDI/HD-SDI, external MPEG encoder, ASI/IP bridge, and EAS hardware candidates; lists signal/control direction, timecode/clock, status, fail-safe, capture method, and Downlink/Oob ownership; and nominates one named model/revision for the first isolated bench. Each interface/model has a visible `documented`, `adapter implemented`, or `device verified` status with the exact evidence needed for promotion. Broad class support is not claimed.

### HW-2 — Demonstrate one named retired-device adapter

- **Owner / handoff:** `dl-dev-core` or `dl-dev-rf` per HW-1 → `dl-qa`; **build hold on HW-1, interface design, named device, and isolated bench**.
- **Done when:** One selected device is connected through its documented station-side adapter; a self-authored fixture, timecode/clock and control/status transcript, failure case, and observed media or TS capture are recorded against exact device and code revisions. Its status advances to `device verified` only for that model/revision and interface. Any Oob-side output adapter is handled in its own project.

### QAM-1 — Specify separate DCT and standalone clear-QAM receiver proofs

- **Owner / handoff:** `dl-architect` with Oob counterpart → `dl-po`, `dl-qa`; **design dependency on SEAM-HD-1 and Oob output ownership**.
- **Done when:** A design note distinguishes the **accepted SD** PMT-free Downlink input and any jointly amended contribution shape from Oob's complete receiver-facing TS. It names service/table/descriptor and codec expectations; separates an early-HD DCT path dependent on Oob lineup/VCM/provisioning from a standalone in-the-clear scan/manual-tune path; and records named receivers, isolated 64/256-QAM output modes, measured capacity/overhead and PCR/buffer bounds, separate capture recipes, and failure cases. Oob owns modulator/RF and downstream PSI/SI; no receiver compatibility is claimed without its own observed verdict.

### STR-1 — Define the timed MPEG-2 TS builder

- **Owner / handoff:** `dl-architect` with `dl-dev-rf` → `dl-dev-core`, `dl-qa`; **design ready after TIME-1 and FEED-1 verdict**.
- **Done when:** A design note assigns ownership of encoding/normalization, PES timestamps, 188-byte TS packetization, the accepted SD PAT sentinel (`0x1FF9`)/no-PMT input shape, PID and continuity counters, adaptation-field PCR, pacing, source switches, and measured clock tolerances. It names an independent capture/inspection method. A rejected sentinel fixture blocks any builder design that assumes `ts_pat_plus_elementary_pids` until both seams are amended.

### UP-1 — Define the monitored logical uplink handoff

- **Owner / handoff:** `dl-architect` → sponsor uplink-fidelity direction → `dl-dev-rf`, `dl-qa`; **design ready**.
- **Done when:** A design note locates Master Control output, transport builder, output binding, health counters/alarms, and Oob ingest in one signal-flow diagram; defines what is monitored at each side; and states whether a later isolated satellite-chain simulation is in scope. It adds no physical RF operation or Oob write path by implication.

### MIR-1 — Define and exercise the read-only Oob lineup mirror

- **Owner / handoff:** `dl-architect` design → `dl-dev-core` client → `dl-qa`; **design ready, client held on outage policy**.
- **Done when:** The client reads `GET /lineup`, `GET /vcm`, and `GET /brand-skin/slot` without a write call; validates the channel mapping and observed revision; records a reproducible unavailable/stale response case; and follows the sponsor's documented loss-of-mirror behavior. A transcript and exact Oob revision accompany any interoperability claim.

### FEED-1 — Verify the accepted SD sentinel feed shape

- **Owner / handoff:** `dl-dev-rf` with Oob counterpart → `dl-qa`, `dl-architect`; **bench planning ready; observed verdict held on a named Oob ingest parser/bench and Oob PM gate fit; experiment before production stream-shape freeze**.
- **Done when:** A generator independent of the Downlink production builder produces self-authored SD 480i MPEG-2/AC-3 or MP2 elementary streams with recorded version/hash. Two fixtures share the same PES/PCR: positive **C** (PAT reference to unused `0x1FF9` sentinel, no PMT) and negative **A** (complete PAT+PMT). An independent analyzer inspects framing, PAT/PMT, PIDs, PES, continuity, PCR/PTS and codecs. Isolated Oob ingest logs separate accept/reject and downstream table verdicts for each fixture at exact revisions. The written Oob rejection rule for A must be reconciled in [#175](https://github.com/OnTheStruggleBus/oob-system/issues/175). If C rejects, builder work assuming the accepted shape stops; any alternative requires an explicit amendment. See [session 006](architecture/sessions/006-accepted-sd-seam.md).

### FEED-2 — Specify worker plan, fallback, and recovery protocol

- **Owner / handoff:** `dl-architect` → sponsor policy decision → `dl-dev-core`, `dl-dev-rf`; **design ready after TIME-1 and MCR-1**.
- **Done when:** A design note defines atomic plan revision and acknowledgement, staged fallback readiness, independent worker lifetime, active item end, outage alarm/lease policy, restart reconciliation, and stale/duplicate command rejection. It requires a fallback matching the active item's video/audio profile for the first HD proofs, rejects silent SD↔HD or 1080i↔720p transitions, and identifies measurable frame/timecode, PCR, and continuity criteria for FEED-3, HD-2 and HD-3. A later profile-switch contract remains a separate design decision.

### FEED-3 — Build and capture one-channel feed continuity

- **Owner / handoff:** `dl-dev-core` and `dl-dev-rf` → `dl-qa`; **held on MEDIA-2, TIME-1, MCR-1, STR-1, UP-1, FEED-1, FEED-2, and ADR-001 disposition**.
- **Done when:** The SD baseline proves that a control-process restart during the active item leaves a valid timed TS; if the item ends before recovery, the worker switches to the staged same-profile fallback; recovered control reconciles before issuing a replacement plan. Captures plus as-run logs show frame/timecode-to-PTS/PCR mapping, PID continuity, paced output, plan revisions, monitored output state, and Oob ingest verdict. HD-2 and HD-3 repeat the relevant continuity proof for their own profiles; SD success does not imply HD continuity. Local tests alone do not satisfy this item.

### PUB-1 — Specify common sideband records and three transport layouts

- **Owner / handoff:** `dl-architect` with Oob counterpart → `dl-dev-core`; **design ready after ST-1**.
- **Done when:** The versioned HTTPS/OpenAPI shape and file-drop/FTP manifests encode the seam's required library and listings fields from one logical revision; independent library/listings bindings are preserved; manifest filenames, atomic publication/read sequence, blob URI syntax, and FTP modes are documented and reviewed across both repos before build.

### PUB-2 — Publish and capture the same sideband revision three ways

- **Owner / handoff:** `dl-dev-core` → `dl-qa`; **held on ST-2 and PUB-1**.
- **Done when:** JSON/HTTPS, file-drop/rsync, and passive anonymous FTP transcripts show the same item, listings, and ETags; a reader never sees a partial manifest; blobs resolve through the selected transport; and Oob consumer responses are recorded separately from Downlink tests. Active FTP is only exercised if a binding opts in.

### INT-1 — Assemble the one-channel integration verdict

- **Owner / handoff:** `dl-qa` → `dl-architect` review → `dl-po` acceptance review → `dl-pm`; **held on the program feed, both sidebands across their three selected transports, and MIR-1 reverse-wire evidence**.
- **Done when:** `lab/captures/` groups fixture inputs, TS and transport transcripts, expected results, observed verdicts, exact Downlink/Oob revisions, and known gaps. A contract-by-transport matrix traces one station revision through program feed, library, listings, and the read-only Oob lineup/VCM/brand-skin mirror. Library and listings have distinct JSON/HTTPS, rsync, and FTP verdicts; the mirror has its own healthy and stale/unavailable transcript and Downlink behavior. The report distinguishes local conformance from Oob acceptance and leaves any unverified behavior explicitly proposed.

## Decisions for Marshal

1. **ADR-001 and continuity policy:** Formally accept, revise, or reject the proposed modular station process and independent worker. Set the maximum tolerated control outage and whether exceeding it alarms while fallback continues or invokes another defined action. The prior choice of a staged fallback loop is already recorded.
2. **Station revision direction:** Choose a whole-snapshot versus per-manifest ETag model and the consistency rule Oob should see when it polls library and listings independently. The architect should bring a concrete design recommendation before schema build.
3. **Mirror outage direction:** Decide whether a validated last-seen Oob lineup/VCM revision may keep one-channel playout running during a mirror outage, and which stale or changed mapping requires operator intervention.
4. **Station operations fidelity:** The 2001–2005 SD/HD target is selected. Set the first self-authored ingest format and minimum Master Control functions (automated cue/take, manual take, fallback, alarms, as-run). Decide whether uplink is only a monitored logical handoff in the first slice or whether a later isolated satellite-chain simulation should be planned.
5. **HD and receiver order:** Architect recommends a self-authored 1080i 30000/1001-frame/s fixture first, then a separate 720p 60000/1001-frame/s fixture, with profile-stable fallback. Select the first early-HD DCT model and standalone clear-QAM receiver for separate isolated verdicts. HD implementation depends on joint Oob seam revision, not on a presumed capability of the current SD binding.
6. **Retired gear and EAS:** Select the first retired source/encoder device and later EAS model to inventory. The station-program versus cable-wide EAS split is selected; device protocols and test authorization remain open.

The accepted SD sentinel shape still needs a captured Oob verdict, and its negative fixture rule and 16-bit PAT program-number mapping need reconciliation. HD ingest profile, receiver-facing clear-QAM mode, and transport filenames/blob syntax need joint Oob bench or contract review. A complete PAT+PMT contribution TS would require both sides to amend the accepted SD seam. Return any material seam change to Marshal. Console UI, physical uplink, EAS hardware attachment, and multi-channel scheduling remain separate from the first SD capture; the station must ultimately feed every configured channel.
