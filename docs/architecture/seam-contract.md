# Station-side seam contract

This is Downlink's first cross-repo commitment, reconciled to Oob's [accepted ADR-006](https://github.com/OnTheStruggleBus/oob-system/pull/177) and accepted PAT-without-PMT seam note at Oob `dev` revision `ff8bcfc348460ff82645f9113dacf54235e3aad6` (2026-12-11). This is an accepted **SD-only design**, not a capture-backed interoperability verdict or a Downlink G0 disposition. Changes to either side require explicit contract reconciliation. Downlink's internal architecture remains open.

## 1. Program feed: Downlink → Oob

Downlink emits UDP/GigE MPEG-2 Transport Stream with 188-byte packets and one PID set per virtual channel. Input TS carries PAT, video and audio PES packetized in elementary PIDs, and PCR in TS adaptation fields on the configured PCR PID. It omits PMT, CAT, and SI. Oob's `oob-mux` composes the PAT/PMT/CAT/SI of its downstream output. Downlink drives PCR; SEM may reclock downstream while software QAM honors it directly.

The Oob binding names `virtual_channel_id`, `multicast_group`, `multicast_port`, `video_pid`, ordered `audio_pids`, `pcr_pid`, `transport_shape=ts_pat_plus_elementary_pids`, `codec_profile=mpeg2_mp_ml_480i`, `audio_codec_profile=ac3_192_384|mp2`, and optional `scte35_pid`. Oob validates MPEG-2 MP@ML 480i and AC-3 192–384 kbps or MP2 at ingest and audits starts, stops, and rejections. Downlink should emit conforming material; Oob remains the ingest authority. A TS/PID/PCR/codec capture is required before claiming interoperability.

The accepted Oob seam note specifies one input PAT entry whose `program_number` maps to the binding's `virtual_channel_id`; its `program_map_PID` is a **no-payload sentinel**, pinned by Marshal to default `0x1FF9`, with no input PMT. The sentinel cannot collide with video, audio, PCR, or optional SCTE-35 PIDs. The note specifies PAT repetition within 100 ms and PCR interval within 40 ms, with Oob ingest defaults `startup_grace_ms=5000` and `steady_state_pat_window_ms=1000`. The exact type/range mapping from Downlink virtual-channel identifiers to the 16-bit PAT program number still needs a field-level check. Oob [bench #175](https://github.com/OnTheStruggleBus/oob-system/issues/175) has no capture yet, and the accepted note's complete-PAT+PMT negative fixture has an unresolved rejection-rule inconsistency; [session 006](sessions/006-accepted-sd-seam.md) tracks it.

## 2. Library metadata: Downlink → Oob

Downlink exposes read-only records with `item_id`, `title`, `duration_s`, `parental`, `content_type`, `artwork_refs[]`, and `library_etag`. Blob references resolve through the chosen transport. The record shape is common across `json_https_pull` (default, versioned OpenAPI), `file_drop_rsync`, and `ftp` (Tribune TMS-shaped; passive default, active opt-in and anonymous allowed per binding). Oob chooses the transport per binding and may keep a derived local-file TTL cache. Exact FTP filenames and blob URI syntax remain open pending capture.

## 3. Listings: Downlink → Oob

The schedule DB is authoritative in Downlink. Read-only listings records contain `channel_id`, `start_utc` (ISO-8601), `duration_s`, `program_id`, optional `episode_id`, `title`, `parental`, and `listings_etag`. They use the same three transport choices, selected independently from the library binding. Oob maps `channel_id` to its virtual channel and may keep a derived local-file TTL snapshot for VueGuide+ and Prevue fallback. Oob's Trafficking overlay may reconcile as-run state locally; it does not edit the Downlink schedule.

For file-drop and FTP, the transfer root has `library/` and `schedule/` subtrees with manifest versions tied to their ETags. The exact on-disk layout remains a contract detail to settle with the first integration capture.

## 4. Lineup mirror: Oob → Downlink

Downlink pulls JSON/HTTPS `GET /lineup`, `GET /vcm`, and `GET /brand-skin/slot` read-only. These carry the carrier and virtual-channel map, VCM revision/payload, and brand-skin slot metadata. The asset is supplied by Downlink; Oob owns the slot. This mirror is not an offline write path or one of the three sideband transports.

## Ownership and evidence

Downlink owns station configuration, library, schedule, program-feed production, and station Console work. Oob owns plant configuration, PSI/SI, modulator adapter, codec acceptance, interactive guides and Prevue renderer. Neither calls a write endpoint in the other repo. Evidence planning covers four logical contracts: program-feed TS inspection, library and listings through each of JSON/HTTPS, file-drop/rsync and passive FTP, and the reverse lineup/VCM/brand-skin HTTPS mirror. All wire captures remain pending.

Oob [PR #178](https://github.com/OnTheStruggleBus/oob-system/pull/178) merged its own theme format and Prevue backend placement at `9d436b0ba17dd858af1f198e40ac9902ccb766b1`. [Session 007](sessions/007-theme-pack-pr178.md) records the earlier cross-repo review. Marshal accepted the [joint theme and asset pack contract v1](theme-asset-contract.md) as a design on 2026-12-12 after [Oob architect and PO review](sessions/008-theme-asset-v1-review.md). Oob adoption and implementation evidence remain pending. The pack does not add a fifth accepted Downlink wire or authorize a Downlink Console. Pack transfer and authored bumper/strip delivery still need a separately reviewed binding and transport before implementation. Downlink does not write Oob firmware prefs or plant state.
