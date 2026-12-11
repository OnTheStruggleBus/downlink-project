# Research round — 2001 station operations, media, timing, and uplink

- **State:** Research and proposed scope implications; not an accepted ADR or wire verdict
- **Date:** 2026-12-11
- **Era scope:** Marshal selected 2001–2005 SD and HD station operation for an isolated lab. See the [HD and retired-hardware research](2001-2005-hd-hardware.md). The SD-only first wire contract remains in force pending joint revision.
- **Boundary:** Downlink's current program-feed contract remains UDP/GigE MPEG-2 TS into Oob. Oob retains plant configuration, downstream PSI/SI, modulator adaptation, and box-facing RF. No physical satellite uplink or on-air signal is authorized by this research.

## What the period sources establish

| Area | Period evidence | Consequence for Downlink scoping |
| --- | --- | --- |
| Master control | A 2000 automation account separates media management, the event playlist, and device control; it notes that a device server could keep running a loaded playlist while other systems were offline, and that as-run information returned to traffic. A 2001 account describes air-log input, tape ingest, server playout, a cuts-only switcher, and separate media-preparation and on-air computers. [Broadcast Engineering, Oct 2000](https://www.worldradiohistory.com/Archive-All-BC-Engineering/BE/00s/BE-2000-10.pdf#page=81); [Dec 2001](https://www.worldradiohistory.com/Archive-All-BC-Engineering/BE/00s/BE-2001-12.pdf#page=75). | Treat Master Control as an operational chain: playlist/event authority, cue and take, source selection, tally/status, alarms, and as-run events. The independent continuity worker in proposed ADR-001 resembles the period device-control separation, but its protocol still needs a decision. |
| Media | A 2001 asset-management article defines an asset as essence plus metadata and shows ingest, online store, archive, and airplay linked through asset management. It lists technical metadata such as bit rate, television standard, and file format. [Broadcast Engineering, Oct 2001](https://www.worldradiohistory.com/Archive-All-BC-Engineering/BE/00s/BE-2001-10.pdf#page=76). | Media intake, identification, inspection, readiness, staging, and fallback availability must precede a committed playout plan. A library record alone does not prove an asset is playable. |
| Transmission/uplink | A 2003 network-origination case shows monitored primary and backup routing from playout/master control to a separate transmission-control area for signal processing, monitoring, and satellite uplink control. [Broadcast Engineering, Jun 2003](https://www.worldradiohistory.com/Archive-All-BC-Engineering/BE/00s/BE-2003-06.pdf#page=46). | Model a separate, monitored *logical* program-output/uplink handoff after Master Control. Decide whether Downlink ever simulates a satellite chain; keep physical RF and Oob plant operations outside this slice. |
| Stream timing | ITU-T H.222.0 (2000), equivalent to ISO/IEC 13818-1:2000, defines 188-byte TS packets, PES multiplexing, and system, presentation, and decoding timestamps. [ITU-T H.222.0 (02/2000)](https://www.itu.int/itu-t/recommendations/rec.aspx?lang=en&rec=5142). | Stream building needs a clock and packet-timing design, not only a PID writer: PES timestamps, TS continuity, PCR and output pacing must be inspectable through source switches and restart. The seam's unusual PAT-without-PMT input remains a bench question. |
| Timecode | SMPTE's time-code explanation describes frame or field labels, drop-frame mode, and their use in production and post-production. The period's SMPTE 12M practice should inform the operator-facing source labels; the current explanation is used only for stable fundamentals, not to import later features. [SMPTE, Understanding Standards: Time Code](https://www.smpte.org/blog/understanding-standards-time-code?hs_amp=true). | Keep source timecode, schedule UTC, exact frame counts, and MPEG PCR/PTS/DTS as distinct domains with documented conversions. Drop-frame changes numbering, not the media frame rate or TS clock. |

These period descriptions show possible station architectures, not a mandate to reproduce the named vendors or hardware. In particular, the 2001 article calls MXF a proposed exchange standard; the first Downlink slice should not assume MXF as its required ingest wrapper.

## Proposed system model for the first slice

```text
self-authored source + rights/provenance
    → immutable media intake → technical inspection/QC → playable derivative + metadata
    → ready-to-air and fallback staging → schedule/event plan
    → Master Control cue/take/as-run → timed PES/TS builder
    → monitored logical program-output handoff → Oob ingest
```

The authoritative station process owns media and schedule writes and playout decisions. The independent worker can execute only a committed, versioned plan and staged media, as proposed in ADR-001. The output handoff is the existing UDP/GigE seam. A future satellite-uplink simulation, if selected, should be a separate adapter or bench model with its own contract; it must not silently change the Oob input format or control Oob's RF path.

### Priority 0: media readiness and timebase contracts

Before a plan can be committed, the station should know the exact asset identity and source provenance, a content hash, source and normalized technical properties, duration in exact frames, video cadence/field order, audio layout and rate, source timecode with its rate and drop-frame flag, QC verdict, and availability of the playout derivative and fallback. These are **proposed internal fields**, not additions to the Oob library record. Unsupported or incomplete material should remain unready; a catalog entry must not imply on-air readiness. The first test fixture stays self-authored.

The timebase design should state four separate values and the conversion evidence: (1) schedule wall-clock UTC, (2) source timecode label and its rate/drop-frame mode, (3) frame-accurate playout position and event boundaries, and (4) MPEG PCR/PTS/DTS and paced TS output. Include a mapping for 30000/1001-frame/s 480i material, explicit rounding rules, day rollover, source in/out points, timestamp wrap/discontinuity policy, and restart/fallback transitions. Tests should use independent expected frame/timestamp calculations rather than restating the conversion code.

### Priority 1: Master Control and stream construction

Specify an event log with planned, cued, taken, completed, failed, and fallback states; source selection; manual take authority; worker acknowledgements; and immutable as-run facts with actual UTC/frame boundaries. Operator-visible alarms and output monitoring belong in this design even if the Console UI waits. A control restart must reconcile the worker's observed state before sending a new plan.

Specify the encoder/normalizer-to-PES-to-TS stages and which stage owns each clock, PID, continuity counter, PAT, PCR insertion, and packet pacing. Capture the output and inspect video/audio codec pins, timing, continuity, source switch, and Oob accept/reject response. Do not treat an encoded file, a packet dump, or a local unit test as proof of a continuous program feed.

### Priority 2: logical uplink and operations evidence

Give the outgoing feed an explicit destination binding, health state, output counter/alarms, and a monitored boundary between Master Control and the Oob ingest receiver. The period examples used separate transmission control and redundant signal paths, but the first Downlink slice can model the responsibilities without building a physical satellite earth station. A later satellite-uplink emulator would require a sponsor decision on fidelity, signal format, receiver, monitoring, and lab safety before design.

### Later capability: program break-in and EAS equipment

Period EAS equipment was a separate control and media source. The [TFT EAS 911 encoder/decoder manual](https://www.steampoweredradio.com/pdf/tft/manuals/TFT%20Model%20EAS%20911%20Emergency%20Alert%20System%20Encoder%20and%20Decoder%20Manual.pdf#page=46) documents an on-air relay, audio output, and a serial interface to a character generator, including an acknowledgement sequence. Its practice mode inhibits the on-air relay. The [2004 FCC Part 11 text](https://www.govinfo.gov/content/pkg/CFR-2004-title47-vol1/pdf/CFR-2004-title47-vol1-part11.pdf#page=14) distinguishes cable-wide video interruption/audio alert from the full message on one or more channels. These are research inputs, not a selected device or an EAS compliance design.

Downlink should reserve a future **authorized interruption event** in Master Control: source and priority, start frame, graphic layer, audio replacement or mix, duration/end condition, return-to-program behavior, operator acknowledgement, and immutable as-run entry. A first implementation can use self-authored neutral graphics and sound on an isolated lab channel. An EAS-hardware adapter would be a separate later design with a named device, exact relay/serial/audio/video I/O, health and fail-safe behavior, and a joint Downlink/Oob boundary review. Station-channel insertion and cable-wide headend alerting are different responsibilities; the latter touches Oob's plant.

The [2025 codification of FCC § 11.45](https://www.govinfo.gov/content/pkg/CFR-2025-title47-vol1/xhtml/CFR-2025-title47-vol1-part11.html) restricts transmission of EAS codes, Attention Signals, and recordings or simulations outside actual emergencies or authorized tests. Lab fixtures should therefore use unmistakably non-EAS content and remain on the isolated path. A future real-hardware test plan needs a check of the rules then in force and the applicable operator review before any output path is connected.

## Sponsor and joint-review questions

1. **Uplink fidelity:** The 2001–2005 SD/HD target is selected. Should the first slice represent a satellite uplink as a logical monitored handoff only, or is a later isolated satellite-chain simulation desired?
2. **Master Control scope:** Is a frame-accurate automated playlist with manual take, fallback, alarms, and as-run log the minimum acceptable operating model? This would expand the prior feed-only first slice while leaving the Console UI uncommitted.
3. **Media intake:** Which first-source formats should be accepted for self-authored fixtures? The proposed design records source properties and produces a conforming derivative, but source-format support and preservation policy need selection.
4. **Timecode policy:** Should station schedule times remain UTC while 29.97 drop-frame is the operator-facing label for 480i sources? The architect should define precise conversions and exception handling before implementation.
5. **Oob seam:** Confirm PAT without input PMT at the bench. Any proposed new cue PID, timestamp behavior, or physical uplink path must be reviewed against both seam revisions before implementation.
6. **Interruption/EAS hardware:** Marshal selected Downlink station-program break-ins and Oob cable-wide alerting. Identify an EAS hardware model and intended lab-only interfaces before an adapter is specified.

## Handoff

`dl-architect` should turn the timebase, Master Control event, media-readiness, and logical-uplink boundaries into design notes. `dl-po` should make the minimum slice and acceptance criteria explicit. `dl-dev-core` and `dl-dev-rf` should build only after those boundaries are reviewed; `dl-qa` should prepare independent timing and media-readiness fixtures. No gate or ADR is disposed here.
