# Downlink roadmap — PO scoping draft

- **State:** Scoping draft for Marshal; no gate disposition or new feature authorization implied
- **Date:** 2026-12-11
- **Inputs:** [ADR-000](ADR-000-bootstrap.md), [proposed ADR-001](ADR-001-station-runtime.md), [station seam](architecture/seam-contract.md), [architect session 003](architecture/sessions/003-roadmap-scoping.md), and the [2001 station operations research round](research/2001-station-operations.md)
- **Source revisions:** Downlink `431081016aef77b7f5621ef12b2a613aae749fbd`; Oob `cdaa0a1f9f4ccde7b188f79fc046ddc58c358f92` (proposed ADR-006)

## Authorized outcome and planning limit

ADR-000 authorizes a buildable bootstrap and the G0 review of the seam, workspace, and a plan to validate four wires. Marshal previously selected one modular station process, feed continuity across its control restart, and a designated fallback loop at item end; [ADR-001](ADR-001-station-runtime.md) still awaits formal disposition. This request authorizes scoping a roadmap and putting work in front of dev agents. It does not itself authorize a Console, broader scheduling product, an Oob plant change, or a later Downlink gate.

The first proposed product slice is **one channel, one self-authored item, one staged fallback asset, one authoritative schedule/library revision, a media-readiness path, a Master Control event/as-run path, a defined timebase, a monitored logical output, and four observed seam flows**. Its acceptance target is traceability of the same revision and actual playout event through media, station state, program feed, library/listings publication, and Oob's read-only lineup mirror. This is a planning target; wire behavior remains proposed until captured.

## Sequence and handoffs

| Stage | Observable outcome | Work that can proceed | Hold before dependent build |
| --- | --- | --- | --- |
| G0 preparation | Review packet links the reconciled seam, build checks, and four reproducible capture recipes | G0-1, G0-2 | Marshal or authorized collaborator alone dispositions G0 |
| Station model | One schedule/library authority and versioned, consistent publication contract | ST-1, ST-2 design | Sponsor chooses revision and storage semantics; architect reviews cross-repo shape |
| Media and timebase | A clip is inspected and staged before it can be scheduled; UTC, source timecode, frame position, and PCR/PTS/DTS have explicit conversions | MEDIA-1, TIME-1, then MEDIA-2 | Sponsor selects first source format; architect reviews timebase contract |
| Master Control and output | A one-channel air event can be cued, taken, logged, and monitored at the program-output handoff | MCR-1, UP-1 | Sponsor selects minimum Master Control and uplink fidelity; no physical RF implied |
| One-channel bench | A self-authored fixture yields an inspected TS and a separately recorded Oob ingest verdict | FEED-1 bench | PAT-without-PMT behavior is measured with Oob; amend the seam if needed |
| Stream construction and continuity | Stream clocks/PIDs/pacing are designed; control restarts while the worker emits a timed active item or staged fallback | STR-1, FEED-2 design, then FEED-3 build | TIME-1 and MCR-1 before stream/worker design; ADR-001 disposition and outage/alarm policy before build |
| Sidebands | The same library/listings revision is read through HTTPS, rsync, and passive FTP | PUB-1 design, then PUB-2 build | Joint Oob agreement on manifests, blob references, and atomic reads |
| Integrated evidence | QA can reproduce the four captures and identify the Oob response at exact revisions | INT-1 | Never infer Oob or box acceptance from local tests |

Later gate names, entry criteria, and dates remain open for a Downlink PM proposal and sponsor decision. The ordering above is a dependency plan, not a gate sequence.

## Research-led priority change

The [period research](research/2001-station-operations.md) makes media readiness, Master Control event state, frame/timecode semantics, stream construction, and the monitored output handoff part of the **first-slice design**, ahead of broad sideband or Console work. MEDIA-1, TIME-1, MCR-1, and UP-1 can be claimed for design now; STR-1 follows TIME-1. MEDIA-2 is the first media implementation task and is held on MEDIA-1 and the source-format decision. FEED-3 must consume the timebase, stream, Master Control, and uplink contracts; its existing capture criteria remain mandatory. The first slice still uses self-authored media and the isolated lab path.

The requested **later program-interruption capability** adds a break-in design track after the first one-channel Master Control model. MCR-2 defines graphics/audio priority, triggering, and clean return to program; MCR-3 is a held lab implementation using neutral self-authored content. EAS-1 separately researches a named hardware adapter and the Downlink/Oob ownership boundary. These items do not authorize real EAS signals, hardware attachment, or cable-wide alerting in the first slice.

## Board-ready work

Each item needs a PR that names scope, gate, governing design, checks, wire evidence where applicable, and known gaps. QA reviews evidence and architect reviews boundary drift against exact revisions. The PO accepts an implementation only against its recorded revision and criteria; Marshal or an authorized collaborator handles merge and gate disposition.

### G0-1 — Reconcile and pin the four-wire contract

- **Owner / handoff:** `dl-architect` → `dl-qa`, `dl-pm`; **ready for design work now**.
- **Done when:** A review note names both repository SHAs, compares each of the four flows and ownership rules field by field, records any discrepancy or explicitly records none, and links a proposed contract amendment for every discrepancy. Oob ADR-006 status is recorded as proposed or its observed current status. No acceptance claim is made.

### G0-2 — Prepare the reproducible G0 evidence packet

- **Owner / handoff:** `dl-qa` with `dl-dev-rf` for TS recipe and `dl-dev-core` for transport recipes → `dl-pm`; **ready now**.
- **Done when:** The packet contains outputs of `cargo fmt --check`, `cargo check --workspace`, and `cargo test --workspace`; a self-authored fixture manifest; commands and expected inspection fields for TS/PID/PCR/codec, JSON/HTTPS, rsync, and passive anonymous FTP; and the intended `lab/captures/` layout. Missing captures are marked pending, not passing. No signal is routed outside the isolated lab path.

### ST-1 — Decide station identifiers and publication revisions

- **Owner / handoff:** `dl-architect` → sponsor decision → `dl-dev-core`; **design ready, implementation held**.
- **Done when:** A design note defines stable item, program, channel, and virtual-channel identifiers; the authoritative schedule/library transaction; whether ETags identify whole snapshots or manifests; how independently polled library and listings records are paired; and stale or partial revision behavior. It lists alternatives and a sponsor decision request before a storage schema or cross-repo interface is committed.

### ST-2 — Implement one authoritative fixture-backed station state

- **Owner / handoff:** `dl-dev-core` → `dl-qa`; **held on ST-1, MEDIA-2, and sponsor scope**.
- **Done when:** One ready-to-air self-authored item and one channel schedule are imported through the chosen Downlink write path; reads return stable identifiers and revision values from a committed state; an interrupted update cannot expose a mixed library/listings pair; tests cover revision replacement and rejection of invalid or unready media references. Code and docs agree on crate ownership without treating bootstrap crate names as final.

### MEDIA-1 — Define media intake, QC, and ready-to-air states

- **Owner / handoff:** `dl-architect` → sponsor source-format direction → `dl-dev-core`, `dl-qa`; **design ready**.
- **Done when:** A design note separates immutable source from playout derivative, defines provenance/hash, exact frame duration, source timecode/cadence, audio/video technical metadata, QC verdict, readiness and fallback staging, and names the first self-authored source format. A library record alone cannot mark an unverified asset ready. No new Oob record field is assumed.

### MEDIA-2 — Ingest and stage one self-authored item and fallback

- **Owner / handoff:** `dl-dev-core` → `dl-qa`; **held on MEDIA-1 and source-format direction**.
- **Done when:** Import records source hash/provenance and technical metadata, creates or validates a seam-conforming derivative, rejects incomplete or unsupported media, and stages both item and fallback before a playout plan can commit. A reproducible fixture shows QC pass and fail paths, exact frame duration, and no partial ready state.

### TIME-1 — Define station timebase and timecode conversions

- **Owner / handoff:** `dl-architect` → `dl-dev-core`, `dl-dev-rf`, `dl-qa`; **design ready**.
- **Done when:** A design note distinguishes UTC schedule instants, source timecode labels/rate/drop-frame mode, exact frame counts, and MPEG PCR/PTS/DTS; specifies conversion/rounding, in/out points, day rollover, timestamp wrap, restart and fallback discontinuity policy; and gives independent expected-value examples for 30000/1001-frame/s 480i material.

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

### STR-1 — Define the timed MPEG-2 TS builder

- **Owner / handoff:** `dl-architect` with `dl-dev-rf` → `dl-dev-core`, `dl-qa`; **design ready after TIME-1**.
- **Done when:** A design note assigns ownership of encoding/normalization, PES timestamps, 188-byte TS packetization, PAT, PID and continuity counters, adaptation-field PCR, pacing, source switches, and measured clock tolerances. It names an independent capture/inspection method and preserves the current no-input-PMT seam as an unverified bench condition.

### UP-1 — Define the monitored logical uplink handoff

- **Owner / handoff:** `dl-architect` → sponsor uplink-fidelity direction → `dl-dev-rf`, `dl-qa`; **design ready**.
- **Done when:** A design note locates Master Control output, transport builder, output binding, health counters/alarms, and Oob ingest in one signal-flow diagram; defines what is monitored at each side; and states whether a later isolated satellite-chain simulation is in scope. It adds no physical RF operation or Oob write path by implication.

### MIR-1 — Define and exercise the read-only Oob lineup mirror

- **Owner / handoff:** `dl-architect` design → `dl-dev-core` client → `dl-qa`; **design ready, client held on outage policy**.
- **Done when:** The client reads `GET /lineup`, `GET /vcm`, and `GET /brand-skin/slot` without a write call; validates the channel mapping and observed revision; records a reproducible unavailable/stale response case; and follows the sponsor's documented loss-of-mirror behavior. A transcript and exact Oob revision accompany any interoperability claim.

### FEED-1 — Resolve PAT-without-PMT at the isolated bench

- **Owner / handoff:** `dl-dev-rf` with Oob counterpart → `dl-qa`, `dl-architect`; **bench planning ready**.
- **Done when:** A self-authored one-channel TS capture documents 188-byte framing, PAT contents and program-map reference, video/audio PES PIDs, configured adaptation-field PCR, MPEG-2 MP@ML 480i and AC-3 192–384 kbps or MP2 inspection, and Oob's actual accept/reject verdict. Any contract change is reviewed in both repos before implementation claims proceed.

### FEED-2 — Specify worker plan, fallback, and recovery protocol

- **Owner / handoff:** `dl-architect` → sponsor policy decision → `dl-dev-core`, `dl-dev-rf`; **design ready after TIME-1 and MCR-1**.
- **Done when:** A design note defines atomic plan revision and acknowledgement, staged fallback readiness, independent worker lifetime, active item end, outage alarm/lease policy, restart reconciliation, and stale/duplicate command rejection. It identifies measurable frame/timecode, PCR, and continuity criteria for FEED-3.

### FEED-3 — Build and capture one-channel feed continuity

- **Owner / handoff:** `dl-dev-core` and `dl-dev-rf` → `dl-qa`; **held on MEDIA-2, TIME-1, MCR-1, STR-1, UP-1, FEED-1, FEED-2, and ADR-001 disposition**.
- **Done when:** A control-process restart during the active item leaves a valid timed TS; if the item ends before recovery, the worker switches to the staged fallback; recovered control reconciles before issuing a replacement plan; and captures plus as-run logs show frame/timecode-to-PTS/PCR mapping, PID continuity, paced output, plan revisions, monitored output state, and Oob ingest verdict. Local tests alone do not satisfy this item.

### PUB-1 — Specify common sideband records and three transport layouts

- **Owner / handoff:** `dl-architect` with Oob counterpart → `dl-dev-core`; **design ready after ST-1**.
- **Done when:** The versioned HTTPS/OpenAPI shape and file-drop/FTP manifests encode the seam's required library and listings fields from one logical revision; independent library/listings bindings are preserved; manifest filenames, atomic publication/read sequence, blob URI syntax, and FTP modes are documented and reviewed across both repos before build.

### PUB-2 — Publish and capture the same sideband revision three ways

- **Owner / handoff:** `dl-dev-core` → `dl-qa`; **held on ST-2 and PUB-1**.
- **Done when:** JSON/HTTPS, file-drop/rsync, and passive anonymous FTP transcripts show the same item, listings, and ETags; a reader never sees a partial manifest; blobs resolve through the selected transport; and Oob consumer responses are recorded separately from Downlink tests. Active FTP is only exercised if a binding opts in.

### INT-1 — Assemble the one-channel integration verdict

- **Owner / handoff:** `dl-qa` → `dl-architect` review → `dl-po` acceptance review → `dl-pm`; **held on the four captures**.
- **Done when:** `lab/captures/` groups fixture inputs, TS and transport transcripts, expected results, observed verdicts, exact Downlink/Oob revisions, and known gaps. The report traces one station revision through the four flows, distinguishes local conformance from Oob acceptance, and leaves any unverified behavior explicitly proposed.

## Decisions for Marshal

1. **ADR-001 and continuity policy:** Formally accept, revise, or reject the proposed modular station process and independent worker. Set the maximum tolerated control outage and whether exceeding it alarms while fallback continues or invokes another defined action. The prior choice of a staged fallback loop is already recorded.
2. **Station revision direction:** Choose a whole-snapshot versus per-manifest ETag model and the consistency rule Oob should see when it polls library and listings independently. The architect should bring a concrete design recommendation before schema build.
3. **Mirror outage direction:** Decide whether a validated last-seen Oob lineup/VCM revision may keep one-channel playout running during a mirror outage, and which stale or changed mapping requires operator intervention.
4. **Station operations fidelity:** Confirm circa 2001 SD cable as the target; set the first self-authored ingest format and minimum Master Control functions (automated cue/take, manual take, fallback, alarms, as-run). Decide whether uplink is only a monitored logical handoff in the first slice or whether a later isolated satellite-chain simulation should be planned.
5. **Later interruption and EAS:** Confirm that Downlink should own station-program graphics/audio break-ins and Oob should own cable-wide EAS plant behavior. Name the EAS hardware to research when available; no adapter implementation should assume a device protocol or real-signal authorization.

The PAT/PMT feasibility and transport filenames/blob syntax need joint Oob bench or contract review. Return any material seam change to Marshal. Console UI, graphics implementation, broader source-format support, physical uplink, EAS hardware attachment, and multi-channel scheduling remain outside this first slice pending separate authorization.
