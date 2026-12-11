# Research round — 2001–2005 HD and retired hardware

- **State:** Cited research and proposed scope; no accepted seam change or device interoperability verdict
- **Date:** 2026-12-11
- **Sponsor direction:** Downlink targets both SD and HD in a 2001–2005 station setting, with optional retired equipment in an isolated hobbyist lab. Downlink owns station-program graphics/audio interruption; Oob owns cable-wide EAS plant behavior. This direction does not dispose a gate or ADR.

## Period evidence and practical limits

| Topic | Evidence | Scope consequence |
| --- | --- | --- |
| HD television | [ATSC A/53 history](https://www.atsc.org/wp-content/uploads/2021/04/A53-Part-1-2013.pdf#page=2) records A/53B in August 2001. The [A/53 video-format table](https://web.itu.edu.tr/pazarci/vem/ve02001.html) includes 1080 interlaced and 720 progressive MPEG-2 Main Profile formats through High Level. | Carry explicit SD and HD video profiles. Candidate HD fixtures are self-authored 1080i and 720p; exact rates, colorimetry, audio, captions, and bitrate limits need a profile decision. |
| Early HD cable boxes | The [2003 Motorola DCT6200 installation manual](https://www.manualslib.com/manual/1137884/Motorola-Dct6200.html) lists an MPEG-2 Main Profile High Level processor and 64/256 QAM tuners. | An early HD DCT is a plausible test target, but model, firmware, service signaling, and actual decode must be proven by a closed-lab capture. One model cannot stand for all DCTs. |
| Serial digital and ASI | The [EBU interface overview](https://tech.ebu.ch/files/live/sites/tech/files/shared/tech/tech3361-3.pdf#page=11) distinguishes SD-SDI, HD-SDI, and ASI transport. This later overview is used for stable interface classes, not as proof of a particular 2001 installation. | Treat SDI/HD-SDI ingest, external encoder input, and ASI/IP TS egress as optional adapters with named device profiles. Preserve timecode, field/cadence, embedded audio, and measured latency at the adapter boundary. |
| Cable transport | [ITU-T J.83 Annex B](https://www.itu.int/rec/dologin_pub.asp?id=T-REC-J.83-199704-S%21%21PDF-E&lang=e&type=items#page=40) specifies 64/256 QAM channel transport parameters. [H.222.0](https://www.itu.int/rec/dologin_pub.asp?id=T-REC-H.222.0-201206-S%21%21PDF-E&lang=e&type=items#page=179) maps a program through PAT to PMT and its component PIDs. | A standalone clear-QAM receiver needs a separately validated complete service TS/output path. The current Downlink→Oob input omits PMT by contract and cannot be assumed usable as a direct clear-QAM output. Oob owns QAM plant output. |

## Proposed chain and evidence

```text
self-authored file or isolated retired source
  → source adapter (optional SDI/HD-SDI, deck control, timecode)
  → immutable intake/QC → SD or HD playout derivative
  → Master Control/timebase → encoder/TS builder
  → versioned Downlink→Oob program-feed profile
  → Oob downstream PSI/SI and isolated QAM adapter
  → named early-HD DCT or standalone clear-QAM receiver
```

The SD path remains the current MP@ML 480i binding until its first bench verdict. An HD profile is a proposed extension, not an alias for that binding. Downlink and Oob must agree on format identifiers, MPEG-2 MP@HL constraints, audio, clock/PID limits, captions/metadata handling, and reject behavior before an HD ingest claim. The Oob-side work must include downstream service tables and independent receiver captures. Standalone in-the-clear QAM is a distinct output mode; channel map, PSI/SI, encryption-free behavior, and receiver tuning are device-specific acceptance questions.

Retired gear support should start with a capability inventory and adapter contracts: signal direction/connector, format, clock and timecode, device-control protocol (if present), status/tally, failure mode, and lab isolation. Candidate classes include VTR/deck with RS-422, SDI/HD-SDI capture/playout, external MPEG encoder, ASI bridge, and EAS encoder/decoder. No class is certified merely by defining an adapter. Each claimed device needs its model and revision, fixture, observed signal/control transcript, and a reproducible verdict. Keep any RF output on the isolated Oob-controlled plant path; use licensed or self-authored input.

## Open sponsor selections

1. Pick the first named HD receiver and first retired source/encoder device for bench planning. A DCT6200-class box and one SDI/HD-SDI or ASI device are research candidates, not selected hardware.
2. Select whether the first HD proof is 1080i, 720p, or both, and whether standalone clear-QAM is a required first HD acceptance target. Design both profiles in the roadmap; sequence bench work after the joint seam amendment.
3. Choose an initial self-authored source wrapper and audio/caption expectations for HD media intake. The architect should propose defaults before implementation.

## Handoff

`dl-architect` and the Oob counterpart reconcile the versioned seam; `dl-expert` inventories named hardware; `dl-po` sets acceptance criteria; `dl-dev-rf` and Oob's plant role plan isolated captures; `dl-qa` records independent SD and HD verdicts. G0 and ADR-001 remain open.
