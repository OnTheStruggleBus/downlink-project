# Proposed HD and hardware seam extension

- **State:** Cross-repo design proposal for review; current [station-side seam contract](seam-contract.md) remains binding
- **Source:** Oob accepted ADR-006 and accepted SD-only sentinel seam note at `ff8bcfc348460ff82645f9113dacf54235e3aad6`; Oob ADR-014 and ADR-015 remain proposed. Downlink [research](../research/2001-2005-hd-hardware.md) and [session 006](sessions/006-accepted-sd-seam.md) record the pending HD extension.
- **Broader sponsor product direction, 2026-12-11:** Support both SD and HD for a 2001–2005 closed lab; allow retired hardware adapters; Downlink station-program interruption, Oob cable-wide EAS plant behavior. This proposal is post-MVP: current sponsor-authorized v1 targets SD only, and this line does not authorize HD implementation.
- **Tracking:** Downlink [FEED-1](https://github.com/OnTheStruggleBus/downlink-project/issues/5), [SEAM-HD-1](https://github.com/OnTheStruggleBus/downlink-project/issues/27), and [QAM-1](https://github.com/OnTheStruggleBus/downlink-project/issues/24); Oob [input-shape bench](https://github.com/OnTheStruggleBus/oob-system/issues/175) and [HD ingest and clear-QAM path](https://github.com/OnTheStruggleBus/oob-system/issues/174).
- **Adversarial correction:** [Session 004](sessions/004-adversarial-seam-recovery.md) defines the fail-fast PAT/PMT experiment, evidence matrix, and proposed HD/receiver proof split. It does not alter this proposal's status.

## Contract delta to review with Oob

1. **Versioned ingest profile:** Retain `mpeg2_mp_ml_480i` as the existing SD profile. Propose distinct MPEG-2 MP@HL HD profiles for 1080i and 720p with explicit frame rate, raster, aspect, field order, colorimetry, audio, captions, bitrate, and acceptable TS/PCR timing. Do not infer acceptance from a receiver's output connector or from a local encoder test.
2. **Binding and rejection:** Add an explicit negotiated profile identifier and capability/rejection rules so Oob can reject unsupported HD without interpreting it as SD. Define whether one virtual channel may switch SD/HD profiles, and the effect on program mapping and continuity.
3. **Transport shape:** The accepted SD input shape is PAT plus elementary PIDs/PCR, no input PMT/CAT/SI, with the configured no-payload sentinel PMT PID (default `0x1FF9`). FEED-1 must verify the sentinel fixture and a complete PAT+PMT negative control against Oob at exact revisions before STR-1 freezes packetization. A complete input TS is now an alternative only through a later explicit amendment; Oob remains owner of downstream PAT/PMT/CAT/SI and codec acceptance.
4. **Output modes:** Oob's isolated cable plant and a proposed standalone in-the-clear QAM output are separate from Downlink's program-feed input. The latter requires a full receiver-facing service TS, independent PSI/PMT verification, and named receiver evidence; ownership of the output adapter remains Oob's unless explicitly amended.
5. **Hardware adapters:** Downlink may define station-side source/control and TS handoff adapters for named retired gear. Oob owns QAM/modulator/RF and box-facing adapters. Each adapter has an interface profile, health/fail-safe behavior, timing budget, and fixture/capture requirement. EAS hardware is a separate future boundary review.

## Required review packet

The architect should submit a field-level diff against both source revisions; a candidate SD/HD profile matrix; the first receiver and hardware inventory; self-authored SD and HD TS fixtures with PID/PCR/codec inspection; Oob ingest accept/reject logs; downstream TS/PSI inspection; and box or clear-QAM receiver observations. Mark all wire claims proposed until the corresponding capture exists. This note neither accepts an ADR nor changes G0.
