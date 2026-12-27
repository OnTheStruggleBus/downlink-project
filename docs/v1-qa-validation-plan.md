# V1 QA validation plan — G0 recipes and media intake

- **Status:** Test plan only; no tests, fixtures, captures, consumer verdicts, or gate dispositions are asserted here.
- **Role:** `dl-qa`; 2026-12-26. Prepared against Downlink baseline `e34e5c32bcc5468b443076dc4713393eb8d240b2`, plus the uncommitted [v1 execution start](product/v1-execution-start.md). The working-tree document is not an independently reviewed revision.
- **Authority:** [Station seam](architecture/seam-contract.md), [v1 roadmap](product/v1-mvp-roadmap.md), and [board](board.md). Actual execution must pin the then-current Downlink and Oob revisions and record any contract changes.


**Subsequent owner direction:** Marshal accepted the architect’s findings on 2026-12-26; see [foundation options](architecture/v1-foundation-options.md) for the selected source direction and remaining holds.

## G0 packet and evidence rules

G0 calls for a reviewed seam, a buildable workspace, and a validation plan for four logical wires. This document supplies a proposed recipe, not the entire reviewed G0 packet. The PM records workspace check results and seam review; only Marshal or an authorized collaborator dispositions the gate. Captures are later interoperability evidence, not a prerequisite this plan adds to G0.

For each later run, record an isolated topology, self-authored or licensed fixture recipe and hashes, source and binary revisions, tool versions, configuration/bindings, start/end times, expected result, raw capture or transcript, inspection output, observed result, reviewer and verdict. Store related evidence under `lab/captures/`; omit credentials, subscriber information, box identifiers and copyrighted content. Separate **local check**, **Oob consumer verdict**, and any separately authorized downstream receiver verdict. Mark missing artifacts `pending`, never pass or fail based on their absence. A failed or ambiguous run must retain its actual result, not be replaced by a later pass.

## Four-wire recipe matrix

The library and listings are separate logical contracts and their transports may be chosen independently. Reuse the same controlled logical station snapshot when testing parity, but do not assume the two ETags share one revision or are atomic across independent polls until the joint contract decides that behavior.

| Contract and fixture | Procedure and independent observations | Expected result or remaining decision |
| --- | --- | --- |
| Program feed: one SD channel with synthetic audio/video, known PID binding and default `0x1FF9` sentinel | On an isolated path capture the UDP TS and independently inspect packet size, PAT entry and repetition, PID presence, sentinel absence of payload, PMT/CAT/SI absence, continuity, PCR location and interval, pacing, MPEG-2 MP@ML 480i and audio profile. Preserve analyzer output and send the same candidate to the named Oob ingest bench; save its acceptance/rejection and logs. | Expected shape is 188-byte TS with PAT, elementary PES and PCR; PAT <=100 ms, PCR <=40 ms; sentinel must not collide with configured PIDs. Audio is AC-3 192–384 kbps or MP2. Oob acceptance requires its own recorded verdict. Exact local-to-16-bit program-number mapping remains unresolved. |
| Feed negative controls: complete PAT+PMT TS and collision/timing fixtures | Independently inspect each intentionally altered fixture, then run against the named Oob parser at a pinned revision and record its result. Define each expected error only after reconciliation. | The complete PAT+PMT negative rejection rule is inconsistent in Oob #175; do not prejudge that verdict. Collision and timing enforcement/expectations also need a named agreed test oracle before assigning an Oob pass/fail. |
| Library over HTTPS | Publish a fictional item and artwork reference; capture the versioned request/response, revision/ETag, referenced blob retrieval, and Oob consumer result. Independently compare required fields with source fixture. | Required fields: `item_id`, `title`, `duration_s`, `parental`, `content_type`, `artwork_refs[]`, `library_etag`. A successful local response alone is not Oob acceptance. |
| Library over rsync | Capture publication and read transcript for the same logical item and blob; inspect manifest and ETag, and exercise a reader during a partially prepared update. Record Oob consumer result. | Required logical values match HTTPS; no partially published manifest is visible. Paths, blob URI and atomic publication mechanics await joint contract. |
| Library over FTP | Capture passive FTP publication/read and blob retrieval, anonymous where binding permits; exercise partial update and record Oob consumer result. Test active mode only when explicitly selected in a binding. | Same logical record and no partial manifest; filenames, URI and selected authentication are joint contract details. Redact credentials without losing verdict evidence. |
| Listings over HTTPS | Publish a fictional scheduled entry; capture versioned response and ETag and compare its required values and timestamps against the committed fixture, plus Oob consumer result. | Required fields: `channel_id`, `start_utc`, `duration_s`, `program_id`, optional `episode_id`, `title`, `parental`, `listings_etag`; intended schedule is not as-run. |
| Listings over rsync | Capture publication/read transcript of the same logical entry and manifest/ETag, plus a reader during an incomplete update and Oob consumer result. | Logical values match HTTPS; reader never observes a partial manifest. Cross-poll relationship to library remains undecided. |
| Listings over FTP | Capture passive FTP publication/read and partial-update observation for the same listing; record Oob consumer result; active mode only when opted in. | Values match other selected transports; manifest names and exact layout await bilateral agreement. |
| Read-only lineup mirror over HTTPS | At a named Oob revision capture Downlink's reads of `/lineup`, `/vcm`, and `/brand-skin/slot`, source revision/freshness, and behavior for healthy, unavailable and stale/changed source conditions. Capture requests to verify no Downlink write. | Healthy response preserves Oob mapping and source revision. No stale or changed mapping is mislabeled current. Continuation/intervention expectations await sponsor outage policy and endpoint contract; do not invent behavior. |

**Feed bench preparation:** nominate the Oob parser/owner and revision, prepare the positive and negative fixtures with independent expected properties, agree on the negative rule and mapping, and document network isolation before executing. The accepted input shape remains SD-only; an ordinary mux output containing PMT cannot be assumed conforming. The Oob upstream report is outside this four-wire G0/v1 plan.

## First media-slice fixture matrix

Source format, specific QC thresholds, and process adapter behavior are design inputs still awaiting decisions. Generate every valid fixture from an explicit self-authored recipe on the named test host; retain exact expected values and hashes. Deliberate faults must be controlled and independently verified so a failure identifies the intended condition. No row establishes playout, uninterrupted feed, or Oob interoperability.

| Fixture / fault | Expected observation |
| --- | --- |
| Valid local active and different fallback source | Each becomes ready only after a locally staged derivative has matching recorded byte identity, selected profile, provenance, technical inspection and QC evidence. Both can be selected as distinct plan inputs. |
| Read-only NFS/SMB source, then disconnected after successful staging | Intake does not write the source; locally staged bytes remain accessible and retain verified identity after share loss. Demonstrate only staged access, not worker continuity. |
| Incomplete/truncated and independently corrupted inputs | Each stays non-ready; operator sees the failure and no partial output is represented as a valid staged derivative. |
| Unsupported encoding/profile or inaccessible source | Each stays non-ready with a distinguishable failure; the selected supported profile is not silently changed. |
| Insufficient local space during staging | No ready record is committed for incomplete output; failure is visible. Check cleanup and retry against the agreed MEDIA-1 policy. |
| Source or staged derivative changed after inspection | Previously recorded evidence cannot silently validate the changed bytes; readiness is withheld pending reinspection/restaging as defined by design. |
| Retry after failed import | The failed attempt remains distinguishable; successful readiness requires fresh evidence matching the resulting bytes and profile. |
| Same asset selected as active and fallback | Candidate plan is rejected by the existing distinct-fallback rule; media staging alone does not establish plan validity. |
| Bumper and scheduled interruption assets | Use separately authored ready, unstaged, and incompatible-profile fixtures with independently specified duration/frame and timing facts. Verify only locally staged assets with matching readiness evidence and an approved compatible profile can be selected; incompatible, incomplete, or unverified assets remain unavailable for scheduling. Compare bumper placement and interruption start/end against independently calculated expectations once TIME-1 and MCR-1 define the relevant rules; record those timing verdicts as pending until then. |
| Missing executable, unsupported capability, nonzero exit, timeout, cancellation | Adapter reports the relevant outcome and never marks incomplete media ready; process cleanup and isolation follow the approved adapter design. |
| Named software encode/decode build | Record host, executable version/configuration, exact profile and independently inspected output. Any optional acceleration claim requires its own hardware, runtime, driver, configuration and successful capability evidence. |

The QA execution record must identify setup, source provenance, fixture-generation command or recipe, content hashes, expected and observed outcome, raw logs, inspection tools/versions, candidate revision, and verdict for every row. Capture no private media or credential values. Package/license review before distribution is a separate roadmap condition; this matrix does not make a legal determination.

## Handoff and open questions

- `dl-pm` / `dl-scrum`: include this recipe in the G0 packet, attach exact seam review and workspace-check evidence, and keep owner disposition open.
- `dl-architect`: resolve source format/QC and staging transitions, define publication/revision behavior with Oob, and bring mirror policy options to Marshal. Reconcile feed mapping and Oob #175 before setting negative-control verdicts.
- `dl-dev-core` and `dl-dev-rf`: provide named test builds, toolchain and isolated bench when their dependencies permit. QA will review those exact revisions and evidence; failures return to the relevant developer and boundary drift to the architect.
