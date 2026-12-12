# G0 preparation — seam review and evidence packet

- **State:** Prepared for QA and PM review; G0 remains open. No wire capture or Oob ingest verdict is claimed.
- **Date:** 2026-12-11
- **Downlink revision reviewed:** `14485586e9cf341f4bbfed9edb7f00f242fd0580` (before this packet)
- **Oob revision reviewed:** `ff8bcfc348460ff82645f9113dacf54235e3aad6` on `dev`
- **Scope:** [G0-1](roadmap.md#g0-1--reconcile-and-pin-the-four-wire-contract) and [G0-2](roadmap.md#g0-2--prepare-the-reproducible-g0-evidence-packet). This packet is a review artifact, not a gate disposition.

## G0-1 — four-wire contract comparison

Compared Downlink's [station seam](architecture/seam-contract.md) with Oob's ADR-006, accepted PAT-without-PMT seam note, `docs/architecture/downlink-seam.md`, `docs/facts.yaml`, and `AGENTS.md` at the Oob revision above. ADR-006 and the SD seam note are **accepted** there; ADR-014 (HD) and ADR-015 (standalone clear-QAM receiver) remain proposed. Oob's plant and gate decisions do not transfer to Downlink.

| Flow | Field-level agreement and authority | Open detail or discrepancy |
| --- | --- | --- |
| Program feed, Downlink → Oob | UDP/GigE; 188-byte TS; one PID set and one PAT entry per virtual channel; video and ordered audio PES PIDs; PCR in the configured PID's adaptation fields; no input PMT/CAT/SI. Binding names `virtual_channel_id`, multicast group/port, video/audio/PCR PIDs, `transport_shape`, SD video/audio codec profiles, and optional SCTE-35 PID. Oob validates and audits ingest, then composes downstream tables. Accepted SD note adds no-payload PAT sentinel `0x1FF9`, PAT ≤100 ms, PCR ≤40 ms, 5 s startup grace, and 1 s steady-state PAT window. | Downlink identifier → 16-bit PAT `program_number` mapping is unpinned. The Oob note's complete PAT+PMT negative fixture says to reject at step 5, but step 5 rejects only a non-sentinel PAT **without** a PMT. Oob [#175](https://github.com/OnTheStruggleBus/oob-system/issues/175) needs an explicit corrected rejection branch or revised expected verdict before that comparison is asserted. |
| Library, Downlink → Oob | Downlink owns `item_id`, `title`, `duration_s`, `parental`, `content_type`, `artwork_refs[]`, and `library_etag`. Oob reads via independently bound `json_https_pull` (default, versioned OpenAPI), `file_drop_rsync`, or `ftp` (passive default, active opt-in, anonymous allowed). Artwork resolves through the selected transport. Oob's TTL cache is derived and read-only. | Exact HTTPS routes, blob URI syntax, file-drop and FTP manifest names, and atomic publication sequence remain for joint PUB-1 design and first capture. |
| Listings, Downlink → Oob | Downlink owns `channel_id`, ISO-8601 `start_utc`, `duration_s`, `program_id`, optional `episode_id`, `title`, `parental`, and `listings_etag`. Oob reads through its separate schedule binding over the same three transport options and maps the channel using its lineup. Cache does not write the schedule. | Revision pairing with library, manifest names, and atomic reads remain for ST-1/PUB-1. |
| Lineup/VCM/brand-skin mirror, Oob → Downlink | Downlink pulls read-only JSON/HTTPS `GET /lineup`, `GET /vcm`, and `GET /brand-skin/slot`. Oob owns carrier/virtual-channel map, VCM revision/payload, and slot metadata; Downlink supplies the brand asset. No reverse write path. | Oob's note says no offline cache; Downlink has not selected outage behavior. MIR-1 needs the sponsor's stale/unavailable policy before client behavior is built. |

The four flow descriptions and ownership rules have **no identified contradictory field** between the two seam contracts at the reviewed revisions. The unresolved points above are contract completion or acceptance-test work, not permission to invent a field. One source-of-truth drift existed within Oob: `docs/facts.yaml` still said `ADR-006: proposed` at the reviewed revision, although ADR-006 and its seam note said accepted; Oob PR #178 follow-up `f25be8d` corrected it. The negative-fixture rule needs an Oob #175 note amendment; the identifier mapping needs a joint Downlink/Oob field decision. No Downlink seam amendment is proposed until those decisions change its fields.

## G0-2 — fixture and capture plan

Use self-authored synthetic SD media only. The planned fixture manifest at `lab/fixtures/g0/manifest.json` pairs one item, program, channel, library ETag and listings ETag across all eight capture families; it also names the expected read-only mirror calls. Its `expected_program_library_links` maps the fixture's `program_id` to its `item_id` so QA can compare the separately observed listings and library IDs against the station source. This is fixture metadata, not a new sideband field or proof that Oob joined the records. Its TS controls specify one ten-second MPEG-2 MP@ML 480i clip with authored AC-3 192 kbps audio, virtual channel `1`, video PID `0x0100`, audio PID `0x0101`, and PCR on `0x0100`. Stage a positive TS with PAT `program_number=1`, `program_map_PID=0x1FF9`, no sentinel payload and no PMT/CAT/SI; stage a negative control with PAT `program_map_PID=0x0102` and PMT on `0x0102`. The negative control's Oob verdict is **undetermined** pending the rule correction above. MEDIA-1 and FEED-1 still own the source format and TS construction command; record those commands, tool versions, SHA-256 digests and binding before executing a bench run. The manifest intentionally marks those outputs pending. No media or wire capture is committed by this plan.

Keep each experiment's `fixture.json`, `commands.txt`, raw stream or transcript, `inspection.txt`, `expected.json`, and `verdict.md` together under `lab/captures/g0/<flow>/<run-id>/`. Planned flow folders are `program-feed/`, `library-json/`, `library-rsync/`, `library-ftp/`, `listings-json/`, `listings-rsync/`, `listings-ftp/`, and `lineup-mirror/`. The verdict names exact Downlink and Oob revisions, binding, isolated endpoint, UTC capture time, observed result, and whether it is local conformance or observed Oob acceptance. Keep credentials, subscriber data, box identifiers, third-party media, and uncontrolled-plant captures out of git.

| Capture | Reproducible command pattern and inspection | Expected result; current status |
| --- | --- | --- |
| Program TS | Capture only from an isolated UDP lab endpoint with the exact TSDuck commands below. Inspect packet size/sync, PID map, PAT entry/CRC/repetition, sentinel payload absence, no PMT/CAT/SI, PES codec and audio rate, PCR PID/interval/jitter. Save raw analyzer output and an Oob ingest audit/transcript separately. Repeat for complete PAT+PMT control. | Positive conforms to accepted SD shape; Oob acceptance **pending capture**. Negative has a real PMT; expected Oob rejection branch **pending Oob #175 correction**. No box verdict follows. |
| Library JSON/HTTPS | `curl --fail-with-body --dump-header headers.txt --output body.json "$LIBRARY_URL"`; record TLS peer, status, content type, response ETag and all seven required record fields. Resolve every artwork ref by the bound HTTPS GET and record its ETag. Repeat unchanged and unavailable/stale responses. | Same logical library revision and resolvable blobs; **pending endpoint design and capture**. `$LIBRARY_URL` is the binding's versioned read endpoint, not a pinned route. |
| Library rsync | `rsync -av --itemize-changes "$LIBRARY_RSYNC_SOURCE" snapshot/`; retain the transfer transcript and source manifest. Inspect committed manifest/ETag, seven fields, artwork paths and digests; repeat across a publication update and interrupted transfer. | One complete revision, no partial read; **pending layout and capture**. Source and manifest filenames await PUB-1. |
| Library FTP | `curl --ftp-pasv --user anonymous: --list-only "$LIBRARY_FTP_ROOT/library/"` and fetch the selected manifest/blobs with `curl --ftp-pasv --user anonymous: --dump-header ftp.txt --output artifact "$ARTIFACT_URL"`; retain control transcript, manifest, digests and passive-mode evidence. | Same revision and blobs as JSON/rsync; **pending layout and capture**. Active mode only for an opt-in binding. |
| Listings JSON/HTTPS | `curl --fail-with-body --dump-header headers.txt --output body.json "$LISTINGS_URL"`; inspect status, TLS, ETag, `channel_id`, ISO-8601 `start_utc`, duration, program/episode IDs, title, parental and `listings_etag`. Repeat unchanged and stale/unavailable cases. | Compare the observed `program_id` and library `item_id` with the fixture's expected station link; a wire-level join or same-revision verdict needs the later PUB-1 contract and capture. **Pending endpoint design and capture.** |
| Listings rsync | `rsync -av --itemize-changes "$SCHEDULE_RSYNC_SOURCE" snapshot/`; inspect committed manifest, fields, revision pairing, and interrupted-update behavior separately from library. | No mixed or partial schedule read; **pending layout and capture**. |
| Listings FTP | List `"$SCHEDULE_FTP_ROOT/schedule/"` in passive anonymous mode and fetch the selected manifest with the library FTP command pattern; retain session transcript and inspect fields/revision. | Same schedule revision as other transports; **pending layout and capture**. |
| Reverse mirror JSON/HTTPS | For each of `/lineup`, `/vcm`, `/brand-skin/slot`, run `curl --fail-with-body --dump-header <name>.headers --output <name>.json "$OOB_BASE_URL/<route>"`; record TLS, status, revision/ETag, carrier and virtual-channel map, VCM payload, and slot metadata. Also capture stale and unavailable responses and Downlink's observed handling. | Read-only response and no Downlink write call; **pending Oob endpoints, outage policy and capture**. |

All URLs and transport roots above are supplied by the isolated test binding. Archive the exact expanded commands with secrets removed, tool versions, and expected/actual comparison. JSON, rsync, and FTP need distinct verdicts for **library and listings separately**. The mirror needs its own healthy and stale/unavailable transcript. This plan does not establish any wire result.

The isolated TS capture and first inspection use these verified TSDuck CLI forms; set `LAB_GROUP` and `LAB_PORT` from the isolated binding and run once for each TS control. Record the expanded values, `tsanalyze --version`, and `shasum -a 256 input.ts` in that run's `commands.txt` and `inspection.txt`. The no-PMT input may leave codec identity unresolved in a table-based analyzer; record elementary PES/codec inspection with the FEED-1 builder and Oob ingest instead of inferring it from a missing PMT.

```sh
tsp -I ip "$LAB_GROUP:$LAB_PORT" -P until --seconds 10 -O file input.ts > capture.log 2>&1
tsanalyze --pid-analysis --table-analysis input.ts > analysis.txt
tstables --all-sections --pid 0x0000 input.ts > pat.txt
shasum -a 256 input.ts > input.sha256
```

The manifest's sideband records are fixture inputs, not published endpoint responses. For HTTPS, rsync, FTP and the mirror, substitute only the isolated binding URLs/roots in the table above, save each raw response/transfer transcript, then compare the observed IDs, ETags and mirror mapping to the manifest. Record unavailable/stale behavior as observed rather than assuming a policy. The still-unselected manifest filenames, HTTPS routes, and blob syntax are contract holds under PUB-1; put the selected values in `commands.txt` before any verdict.

The exact workspace command output is committed in `lab/fixtures/g0/workspace-checks.txt` as G0 preparation evidence. It records the base revision, command, exit status and stdout/stderr; it is **not** a transport capture or Oob acceptance artifact.

### `cargo fmt --check`

Pass at the reviewed Downlink workspace, using `/Users/mauthen/.cargo/bin/cargo` because Cargo is not on this shell's `PATH`.

### `cargo check --workspace`

Pass at the reviewed Downlink workspace. The result checks the current scaffold only.

### `cargo test --workspace`

Pass at the reviewed Downlink workspace: 8 unit tests passed, 0 failed; `dl-mux` has 0 unit tests and all doc-test suites have 0 tests. This is not wire evidence.

## Review handoff

`dl-architect` reviews this field comparison and requests the Oob facts/#175 corrections plus the identifier mapping decision. `dl-qa` owns the future fixture and transcript pack; `dl-dev-rf` supplies the isolated TS recipe and `dl-dev-core` supplies transport fixtures. `dl-pm` checks G0 packet completeness. Marshal or an authorized collaborator alone dispositions G0.
