# Home-lab MPEG-2, DVB, and media pipeline

- **State:** Research findings and proposed design implications; not an accepted ADR, seam amendment, or capacity verdict
- **Date:** 2026-12-18
- **Scope:** Home-lab program-feed production intended to approximate station-side workflows while remaining reproducible, observable, and compatible with Downlink's current SD seam
- **Design sources:** [proposed ADR-001](../ADR-001-station-runtime.md), [station-side seam contract](../architecture/seam-contract.md), [station plan foundation](../architecture/station-plan-foundation.md), [channel-template handoff](../architecture/channel-template-handoff.md), [facts](../facts.yaml), and [AGENTS.md](../../AGENTS.md)

## Executive findings

Downlink can use ordinary x86 home-lab hardware and FFmpeg to encode self-authored or licensed files into MPEG-2 SD, with a CPU software encoder as the reproducible baseline and Intel Quick Sync MPEG-2 as an optional acceleration path where the exact CPU, driver, and FFmpeg build expose it. NVIDIA's current FFmpeg NVENC encoder list documents H.264, HEVC, and AV1, not MPEG-2; an NVIDIA GPU may help decode or other codecs but should not be selected on the assumption it hardware-encodes this project's MPEG-2 output. No encoder capability or five-channel capacity is accepted until measured on the target host.

Mount NFS and SMB/CIFS media sources as read-only intake locations, then inspect and copy each accepted asset to local staged storage before it is eligible for playout. This isolates schedule execution from NAS outages, avoids serving active media from a blocking network filesystem, and provides a place to prove bytes, profile, and readiness. Keep the currently active item and the designated fallback staged on dependable local storage as required by ADR-001.

Build media management, channel scheduling, and guide listings around Downlink's authoritative read models. Export a revisioned XMLTV compatibility feed for home-lab players if useful, while keeping the seam's JSON/HTTPS, rsync, and FTP listings records distinct. DVB SI (including EIT) is a separate transport-level guide system. Do not add DVB tables to the accepted Oob feed: the current Downlink-to-Oob input intentionally omits PMT, CAT, and SI, and Oob owns downstream tables and guide rendering.

## 1. MPEG-2 encoding and the transport seam

ISO/IEC 13818-1 defines the MPEG-2 system layer: it synchronizes compressed streams, interleaves them, manages decoder buffering and timing, and multiplexes/signals components. MPEG-2 video coding is a separate compression layer. The distinction matters: encoding an MPEG-2 video elementary stream does not itself create a valid, timed program feed. The encoder, audio encoder, PES packetization, timestamps, PCR, transport packetization, PAT, and seam-specific table policy all need verification. ([ISO/IEC 13818-1 overview](https://www.iso.org/standard/91403.html))

The binding Downlink profile is SD MPEG-2 Main Profile at Main Level, 480i, with AC-3 at 192–384 kbps or MP2. Downlink emits 188-byte UDP/GigE TS packets with PAT, video/audio PES in elementary PIDs, and PCR in the configured PID; the accepted Oob input has no PMT, CAT, or SI and uses the no-payload PAT sentinel `0x1FF9`. Oob, not Downlink, assembles downstream PAT/PMT/CAT/SI. Treat this as the required first feed target; do not substitute a generic DVB or ATSC mux profile for the seam. ([seam contract](../architecture/seam-contract.md))

FFmpeg supplies a useful toolchain for decoding, filtering, MPEG-2 video/audio encoding, timing, muxing, and UDP output. However, the documented MPEG-TS muxer emits both PAT and PMT and has ordinary PMT PID, PAT/PMT repetition, PCR PID, rate, and DVB System B options. Its documented controls do not provide the accepted no-PMT sentinel behavior. Therefore vanilla `ffmpeg -f mpegts` output is a useful intermediate or analyzer fixture, not evidence of seam-conforming output. Downlink needs a deliberate TS assembly/adaptation stage (or equivalent implementation) that preserves correctly timed PES/PCR while writing exactly the accepted input shape. Capture and inspect output independently before claiming compliance. ([FFmpeg MPEG-TS muxer options](https://ffmpeg.org/ffmpeg-formats.html#mpegts))

For each source/profile, make inspection produce evidence rather than a guess: file identity and cryptographic hash; stream inventory; duration and frame rate; interlace and dimensions; codec/profile/level; audio codec, sample rate, channel layout, and bitrate; decode errors; and successful staged derivative identity. Conform or transcode to the binding profile before a media item can enter a candidate plan. Preserve source and derivative identities separately so a re-encode invalidates old readiness evidence.

### Home-lab encoder choices

| Path | Useful role | Constraints and checks |
| --- | --- | --- |
| FFmpeg `mpeg2video` software encoding on a modern x86 CPU | Baseline for reproducible conversions, inspection, test vectors, and profile tuning | Benchmark simultaneous jobs on the actual host. Keep transcodes in a bounded queue so they cannot starve feed workers. Store exact FFmpeg version, command/profile, and input/output hashes with the derivative evidence. |
| Intel Quick Sync Video `mpeg2_qsv` | Optional hardware acceleration on a compatible Intel iGPU and driver/build | FFmpeg documents a QSV MPEG-2 encoder, but support is platform and build dependent. Check runtime encoder availability and options, then validate 480i field order, MP@ML, bitrate, VBV behavior, and decoding with independent tools. Hardware acceleration is not a capacity guarantee. ([FFmpeg codec documentation](https://ffmpeg.org/ffmpeg-codecs.html), [FFmpeg QSV MPEG-2 encoder reference](https://ffmpeg.org/doxygen/trunk/qsvenc__mpeg2_8c.html), [Intel Quick Sync and FFmpeg setup guide](https://www.intel.com/content/dam/www/public/us/en/documents/white-papers/quick-sync-video-installation.pdf)) |
| NVIDIA NVENC GPU | Optional acceleration for supported codecs or decoding in a larger pipeline | Current FFmpeg docs list NVENC encoders for H.264, HEVC, and AV1, not MPEG-2. Do not select a GPU for this MPEG-2 output path without a separate verified encoder implementation. ([FFmpeg NVENC documentation](https://ffmpeg.org/ffmpeg-codecs.html#NVENC)) |
| Capture card or USB video encoder | Optional source acquisition from analog/SDI/HDMI hardware | Capture is an input path, not proof of MPEG-2 encode or TS seam conformance. Specify signal standard, interlace, audio embedding, drivers, and timestamps separately. Keep external RF/modulator equipment out of the initial software feed proof. |

The first useful hardware target is a general-purpose Linux PC or mini-PC with enough local SSD capacity for staged media and measured CPU or compatible Intel QSV throughput. Prefer the path with the most inspectable behavior over a presumed broadcast appliance. A capture card is only needed when a real-time physical source is in scope; file-based home-lab playout does not require one.

### External transcoder, Intel runtime, and packaging boundary

FFmpeg is a strong **external backend candidate**, but it is not yet integrated or adopted by Downlink. Intel's current documentation describes Intel VPL (formerly oneVPL) as the successor to Media SDK and documents FFmpeg's `--enable-libvpl` route for QSV codecs, including `mpeg2_qsv`. Runtime acceleration still depends on the exact FFmpeg build, VPL implementation, GPU generation, driver/runtime, and input/output path; listing a QSV encoder in `ffmpeg -encoders` is not proof that a host actually uses its iGPU. Verify hardware execution, output profile, and software fallback on a named host. ([Intel: VPL in FFmpeg](https://www.intel.com/content/www/us/en/developer/articles/technical/onevpl-in-ffmpeg-for-great-streaming-on-intel-gpus.html), [Intel VPL overview](https://www.intel.com/content/www/us/en/developer/tools/vpl/overview.html), [FFmpeg hardware acceleration documentation](https://ffmpeg.org/ffmpeg.html#Advanced-Video-options))

Keep the tool behind a replaceable Downlink process adapter. The adapter should use argument arrays rather than shell command strings, select a known executable/build, apply bounded time and resource use, log redacted invocation/provenance, and write derivatives to temporary staged paths that Downlink inspects and atomically marks ready. FFmpeg may decode and encode elementary streams or create intermediate outputs; Downlink's stream assembler remains responsible for PAT sentinel `0x1FF9`, absence of PMT/CAT/SI, PID/PCR continuity, and timed UDP/GigE output. GStreamer or another framework can be evaluated behind the same adapter only if it solves a measured requirement FFmpeg does not; any selected plugins and their licenses need the same inventory.

FFmpeg's upstream project states that the default is LGPL 2.1-or-later, while optional GPL components make the FFmpeg build GPL; its compliance checklist specifically calls out build flags, linked libraries, matching source, and build configuration for redistributed binaries. Downlink therefore needs a package manifest for each supported build: exact version/revision, configure/build options, enabled codecs and libraries, license inventory, notices, corresponding source/build scripts and source-offer obligations where applicable. System/user-installed FFmpeg and an optional Downlink-bundled package are separate modes; before bundling or distributing, review the exact package rather than assuming that the upstream project's default license describes every build. GPL or `nonfree` configurations require separate approval and compliant packaging; no legal or codec-patent conclusion is made by this research. ([FFmpeg license and legal considerations](https://www.ffmpeg.org/legal.html))

## 2. DVB is a family of delivery profiles, not a synonym for MPEG-2

DVB uses MPEG-2 transport streams but adds delivery-system and service-information requirements. ETSI EN 300 468 defines tables such as NIT (network/delivery information), SDT (service identity and names), EIT (event names, start times, durations), and TDT/TOT (time and offset). DVB-T, DVB-C, and DVB-S describe distinct physical delivery systems. DVB SI can be used by a receiver to discover services and display event information; EIT is one on-wire representation of guide data. ([ETSI EN 300 468](https://www.etsi.org/deliver/etsi_en/300400_300499/300468/01.15.01_60/en_300468v011501p.pdf), [ETSI description of EN 300 468](https://portal.etsi.org/webapp/WorkProgram/Report_WorkItem.asp?WKI_ID=30942))

For this project, treat the delivery choices as separate adapters:

1. **Downlink feed to Oob:** obey the current PAT-plus-elementary-PIDs contract exactly, including its sentinel and no-PMT rule.
2. **Optional DVB lab adapter:** only after a separate design decision, produce a DVB-compliant multiplex with a defined network/service identity, required SI tables, EIT present/following and schedule policy, clock/time-zone handling, and an explicitly selected DVB-T/C/S modulation or IP delivery profile. It cannot be presented as the existing Oob feed.
3. **Local guide compatibility:** provide XMLTV or another player-oriented listings export from the authoritative schedule. It is not DVB SI, and it is not the Downlink↔Oob wire schema.

This separation keeps a home-lab receiver compatibility experiment possible without changing Oob's ownership or silently assuming a terrestrial, cable, or satellite RF plant. Any transport shape or field crossing the Oob seam requires the contract process in AGENTS.md.

## 3. Timecode insertion and QAM device management

Treat timecode as a frame label, not as a synonym for the MPEG transport clock. Keep these values distinct and map them with integer frame/tick arithmetic: schedule UTC instants; source SMPTE timecode with frame rate and drop-frame mode; exact frame/field position; and MPEG-2 PCR/PTS/DTS. PCR/PTS/DTS make the compressed audio/video play in sync. They do not by themselves preserve the source's human-readable SMPTE label. Downlink's existing TIME-1 design already calls for these domains and conversions to remain explicit. ([TIME-1](../roadmap.md#time-1--define-station-timebase-and-timecode-conversions), [ITU-R BT.1533](https://www.itu.int/dms_pubrec/itu-r/rec/bt/R-REC-BT.1533-0-200106-W%21%21PDF-E.pdf#page=4), [ATSC A/54A guide](https://www.atsc.org/wp-content/uploads/2015/03/a_54a_with_corr_1.pdf#page=61))

For SDI/HD-SDI sources, timecode may arrive as ancillary timecode (ATC/VANC) or a deck's LTC/VITC interface. Preserve source labels through ingest/QC; when transcoding changes cadence, resolve the frame mapping explicitly instead of copying the original labels blindly. For MPEG-2 video, ITU-R BT.1533 describes carrying SMPTE 12M timecode and a reference date-time stamp in MPEG-2 video user data. Treat this as an optional, profile-specific carriage mechanism to evaluate, not a universal property of MPEG-2 or a feature guaranteed by FFmpeg, SEM, or a QAM modulator. ([SMPTE ST 12-2 overview and SDI ancillary placement](https://www.drastic.tv/images/documentation/st0012-2-2014.pdf#page=15), [ITU-R BT.1533](https://www.itu.int/dms_pubrec/itu-r/rec/bt/R-REC-BT.1533-0-200106-W%21%21PDF-E.pdf#page=4))

Add an explicit timecode capability row to the SEM and every named QAM/receiver-facing device profile. Record, per model, firmware, and port: whether it accepts SMPTE timecode or only timed TS; the insertion point and representation (SDI ancillary, MPEG-2 user data, or none); whether it passes, strips, rewrites, or generates that label; whether it reclocks PCR; how it preserves the PTS/DTS-to-PCR relationship; any reference clock or time-of-day input; and what output capture can verify the behavior. A SEM that reclocks PCR must not be assumed to preserve frame labels unless that behavior is separately observed. A QAM device that accepts only a complete TS cannot be fed Downlink's PMT-free seam directly; Oob owns receiver-facing QAM output and its complete service tables. This adds a bench requirement without changing the accepted seam or assigning Downlink a QAM-control write path. ([seam contract](../architecture/seam-contract.md), [HD/hardware seam proposal](../architecture/hd-hardware-seam-proposal.md))

For each device verdict, capture its input and output at the same transition points: initial tune/start; an item splice; bumper or neutral interruption; fallback; and restart/relock. Compare frame labels and frame counts alongside PCR/PTS/DTS, PCR interval/jitter, continuity counters, and observed audio/video synchronization. Include 29.97 drop-frame and non-drop-frame 480i examples, midnight/day rollover, source timecode discontinuity, and missing/invalid timecode. Missing timecode must be reported as unknown/unavailable rather than synthesized from PCR without an explicit policy. QAM-carrier lock alone does not establish timecode or media-clock correctness.

## 4. NFS and SMB media intake

Support both protocol families as explicit, operator-configured read-only media roots:

- **NFS:** support a configured server/export and version/mount policy through the host's NFS client. The Linux NFS client retries indefinitely for a `hard` mount; `soft` or `softerr` can return errors after retries and the manual warns of possible silent data corruption. A remote mount should therefore be an intake dependency, not an active playout dependency. Isolate potentially blocking mount I/O in the ingest worker and keep playback assets staged locally. ([Linux NFS mount documentation](https://man7.org/linux/man-pages/man5/nfs.5.html))
- **SMB/CIFS:** support a configured server/share/path using the host's CIFS client. FFmpeg also documents optional `libsmbclient` URL access, but that path is build dependent and its URL syntax can include a password. Prefer a mounted share plus a protected credential reference; never put credentials in an FFmpeg command, logs, manifests, or git. ([FFmpeg SMB protocol documentation](https://ffmpeg.org/ffmpeg-protocols.html#libsmbclient), [Linux CIFS mount documentation](https://man7.org/linux/man-pages/man8/mount.cifs.8.html))

Proposed intake flow: configure a stable source-root ID and relative path; poll or scan the mounted source; accept only stable/complete files (for example, producer writes a temporary suffix and renames atomically when finished); copy to a unique local staging path; calculate and record a content hash; inspect streams; transcode as required; verify the derivative; then atomically mark it staged. Readiness is tied to the exact source hash, derivative hash, and target channel profile. Permission, mount health, stale file, partial copy, duplicate, unsupported codec, and insufficient-space conditions must be visible as failed or pending ingest states.

Use dedicated least-privilege read accounts and keep secrets by reference outside version control. NFS and SMB metadata and permission models differ; normalize the Downlink catalog around a stable `item_id` and source/derivative records, not a path as identity. A path may move or be renamed; a content hash and explicit re-ingest/revision event make that change auditable. When a share is unavailable, intake pauses and reports the failure; a committed schedule uses already staged local content or its staged fallback rather than blocking on a network read.

## 5. Media management, scheduling, and channel independence

The current design facts require a roster-driven model with a version-one cap of five. Each channel independently owns branding, genre/template, schedule and bumpers, interruption schedule, and transcoding pipeline. Use those as channel-scoped configuration and revisioned read models, not five fixed slots or shared mutable defaults. A common library may be referenced by multiple channels, but each channel's schedule, pipeline selection, branding, and override provenance stays explicit. Raise the limit only after a measured operating envelope and owner decision. ([facts.yaml](../facts.yaml), [channel-template handoff](../architecture/channel-template-handoff.md))

Keep the following concerns distinct:

- **Library authority:** stable item/episode identities, descriptive metadata, artwork references, source locations, derivative inventory, QC and readiness evidence, and revision/ETag. Store bytes separately from metadata; Oob gets only the seam's read-only library records and resolves approved blob references.
- **Scheduling authority:** per-channel entries with unambiguous UTC start instants, duration, program and episode identity, bumper placements, and revision. Bind schedule program identity to a library `item_id` explicitly; never join by title. Model overlaps, gaps, clock changes, late edits, schedule publication, and effective revisions as validation/transaction rules.
- **Interruptions:** keep planned station-program interruptions as a channel-local schedule with its own revision and precedence semantics. Do not confuse those with plant-level EAS, which is outside Downlink authority.
- **Playout plan:** publish an immutable, validated plan for the worker, referencing staged active and fallback assets and the exact configuration/schedule/library/readiness revisions it was checked against. Worker acknowledgement and as-run events are observations, not schedule truth. A shared media transcode queue must not block any active feed.
- **Publication:** publish listings from committed authoritative snapshots using stable channel IDs, sorted events, deterministic serialization, explicit schema version, and a revision/ETag. Preserve the established independent library and listings reads and transports; do not fabricate a single cross-resource transaction guarantee while ST-1 remains open.

Guide information must distinguish **planned listings** from **as-run reality**. Emit Oob's accepted listings record shape from committed schedule snapshots. A home-lab XMLTV adapter can map channels and programme start/stop/title/episode/category data to the open XMLTV format for clients such as TVHeadend, but should carry stable Downlink channel IDs and UTC offsets and be generated from the same committed read model. Keep corrections as new revisions; record worker outcomes and interruptions in append-only as-run data rather than silently rewriting what the schedule said. XMLTV's DTD models channels separately from programme events and uses channel identity plus start/stop times; this is a useful compatibility export, not the authority. ([XMLTV DTD](https://github.com/XMLTV/xmltv/blob/master/xmltv.dtd), [Tvheadend EPG documentation](https://docs.tvheadend.org/documentation/configuration/electronic-program-guide))

Tvheadend is a practical **receiver-side integration target** for a home lab: its documentation describes MPEG-2 support, EPG from DVB or XMLTV, and recording/scheduling behavior. It can help check whether a published stream/listings feed is consumable. It should not replace Downlink as schedule or library authority, and a successful Tvheadend playback is not Oob acceptance or a PAT/PCR/codec capture verdict. ([Tvheadend overview](https://tvheadend.org/p/about), [Tvheadend EPG](https://docs.tvheadend.org/documentation/configuration/electronic-program-guide))

## 6. Suggested home-lab topology and proof plan

```text
NFS / SMB source roots
        │ read-only scan and copy
        ▼
Ingest worker ── inspect / hash / transcode ──► local staged media + QC evidence
                                                     │
Station authority ── committed schedule/library ────┤
        │                                            ▼
        ├── revisioned Oob listings / manifests  per-channel playout plans
        │                                            │
        ├── XMLTV compatibility export              ▼
        └── published Oob library records     independent feed workers (up to 5)
                                                     │
                                                     ▼
                                        PAT/PES/PCR assembly + UDP/GigE TS
                                          (accepted SD seam shape)
                                                     │
                                                     ▼
                                      Oob ingest / lab receiver validation
```

The single modular station authority and independently-lived continuity worker remain the proposed ADR-001 direction. Do not let FFmpeg subprocesses become schedule authorities: they execute immutable plans and return health and as-run observations. Keep one worker per configured feed or an equivalent isolated runtime partition; cap the first release at five channels but keep configuration roster driven.

Before claiming the lab is close to the seam, record:

1. A reproducible input, FFmpeg build/version, selected software or QSV encoder, full encoder profile, and hashes of source and derivative.
2. A multi-hour SD TS capture per channel with 188-byte packet check, PAT program mapping and `0x1FF9` sentinel, no PMT/CAT/SI, PID collision check, MPEG-2 MP@ML/480i inspection, audio codec/bitrate inspection, PCR interval/jitter, continuity counters, UDP loss, and independent decoder result.
3. Oob's positive and negative fixture verdict, audit result, and downstream table inspection. Unit tests or a local player alone do not establish seam acceptance.
4. One-, two-, and five-channel simultaneous encode/playout runs with per-channel continuity and PCR, CPU/GPU/disk/network peaks and headroom; inject a source-NAS outage, NFS/SMB credential failure, transcode saturation, full staging disk, worker restart, and station-control restart. Verify active staged playout and fallback remain independent from ingest and control recovery.
5. NFS and SMB intake tests for enumeration, read-only permission, filename/path edge cases, partial-file detection, interruption during copy, duplicate content, checksum mismatch, share outage/recovery, and secret redaction in process arguments and logs.
6. Schedule/listings consistency checks: UTC boundaries and daylight-saving transitions, stable channel and item IDs, episode identity, bumpers and interruptions, independent channel updates, schedule gaps/overlaps, atomic revision publication, XMLTV parse/import, and as-run reconciliation without mutating the planned listing snapshot.

These are proposed evidence criteria for the architect/QA to refine, not current gate requirements. G0 remains open; no capture exists by virtue of this report.

## Design decisions still needed

1. `MEDIA-1`: supported source formats, ingest-root configuration, QC evidence schema, local staging retention/space policy, source identity versus derivative identity, and NFS/SMB mount lifecycle/secret references.
2. `TIME-1` / scheduling design: UTC and frame/time conversion, schedule editing/commit semantics, bumper placement, interruption precedence, late change rules, validation of gaps/overlaps, and listings publication snapshots.
3. `FEED-1` / `FEED-3`: the exact assembler that emits the no-PMT sentinel shape, SD encoder settings, UDP buffering, worker isolation, PCR continuity across item/fallback boundaries, and five-channel capacity threshold.
4. `ST-1` / publication: revision vectors, independent library/listings ETags, atomic file manifests, XMLTV compatibility endpoint, and consistency behavior when a consumer reads resources at different revisions.
5. `TIME-1` / QAM device profiles: per-device timecode insertion/preservation/retiming behavior; UTC, source timecode, frame, PCR/PTS/DTS mapping; reference-clock assumptions; and captured validation through SEM and any named QAM/receiver paths.
6. Optional DVB: region and physical/IP delivery target, DVB service/network identifiers, SI and EIT scope, receiver matrix, and explicit relationship (if any) to a later Oob seam amendment.

Do not infer acceptance of a codec, input format, DVB output, or software module from this research. Marshal or an authorized collaborator dispositions Downlink gates and ADRs.
