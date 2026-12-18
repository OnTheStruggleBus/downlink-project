# Downlink Console and Oob Console communication needs

**Status:** Proposed cross-repo design note, 2026-12-12. Marshal asked that both apps recognize their respective communication needs. This note is Downlink's producer and consumer view for bilateral review. It does not accept a new seam wire or schema, authorize a Downlink Console implementation, or claim captured interoperability. Downlink's [accepted SD seam](seam-contract.md) remains the authority for its four current logical contracts.

**Reconciliation baseline:** Downlink `main` `03317dadb00a323514d03a71fc631f1fc8e389d9` (merged PR #45); Oob proposed [Console communication note, PR #182](https://github.com/OnTheStruggleBus/oob-system/pull/182), head `e2abb178d82d7e18e0017b087f2f0947dc29fea3`. Oob [PR #181](https://github.com/OnTheStruggleBus/oob-system/pull/181) proposes the Console widget and a fifth, Oob → Downlink `upstream-report` wire; [PR #179](https://github.com/OnTheStruggleBus/oob-system/pull/179) is the theme-pack boundary dependency. Their integration and any change to this accepted Downlink seam need explicit reconciliation. The proposed report is not part of the accepted four-contract Downlink baseline.

## Each Console's information needs

| Console and view | Source and direction | Needed meaning | Local authority and action |
| --- | --- | --- | --- |
| Oob Console Customer Manager's proposed Downlink widget | Downlink → Oob, candidate projection on the existing listings feed | Station identity and operator-facing name, channel or lineup relationship, source revision; stable PPV event identity bound to the selected schedule entry, with timing and availability context | Downlink owns station and event records. Oob reads them; a purchase-on-behalf writes only Oob's own `invoice_line`, with the Downlink event ID as a reference, through `oob-dac`. |
| Oob Console VueGuide+ Studio's proposed Downlink widget | Downlink → Oob, candidate projection on the existing library/metadata wire | Graphics and Prevue asset or package identity, content type, version, provenance, manifest reference and retrievable blobs | Downlink owns its catalogue and source assets. Oob imports a selected package only through its own `oob-dac` validation path into the Oob theme-pack store. Oob's [accepted ADR-013 theme-pack format](https://github.com/OnTheStruggleBus/oob-system/blob/dev/docs/ADR-013%20%E2%80%94%20Theming%20System%20and%20Pluggable%20Prevue%20Backends.md) governs package contents; Downlink adoption, transport and catalogue indexing still need agreement. |
| Downlink Console's station and plant views | Oob → Downlink, existing read-only lineup/VCM/brand-skin mirror | Carrier and virtual-channel mapping, VCM revision and payload, brand-skin slot metadata, source revision and observation time | Oob owns plant facts. Downlink reads them for station planning and changes only Downlink-owned station state. A stale mirror is not evidence of current plant configuration. |
| Downlink Console's proposed reporting view | Oob → Downlink, proposed `upstream-report` file/rsync wire in Oob PR #181 | Reporting period, file identity, PPV fee/carriage/churn content, local receipt and parse state | Oob owns billing and report generation. Downlink may store append-only receipt metadata and show it. A receipt does not mutate an Oob report or billing row. This row is conditional on bilateral acceptance of the fifth wire. |

The first two rows are **candidate projections within the existing listings and library contracts**, not new transports or accepted field additions. Current [seam records](seam-contract.md) contain `channel_id`, `program_id`, and `artwork_refs`, but those alone do not identify a station catalogue, a PPV event, or a complete graphics package. Exact field names, optionality, versioning, manifest paths, retention, and transport parity across JSON/HTTPS, file-drop/rsync and FTP remain open. The Downlink producer and Oob consumer must approve one field-level contract before either app claims the data is available.

## Authentication and app boundaries

Downlink owns a read-only data surface for the selected library and listings bindings. The Oob-side proposal is for `oob-dac` to use a per-binding Downlink read credential **server-side** and return a restricted read model to its authenticated Oob Console. The browser must not receive that credential, a raw authenticated Downlink URL, or a Downlink write capability. Downlink read authorization and Oob Console user authorization are separate decisions. Downlink's future design must pin credential provisioning, rotation, and the record-level permissions of each binding before implementation.

Downlink pulls the existing Oob lineup/VCM/brand mirror with a read-only binding credential and Oob-side access control. The credentials and endpoint detail beyond the accepted mirror routes remain to be negotiated. Neither Console uses the other repository's write endpoint. Downlink's proposed report receiver handles files and local receipt metadata; it supplies no reverse write or acknowledgement that changes Oob state.

## Freshness, failure and operator meaning

| Downlink-side surface | Required visible state before Console implementation |
| --- | --- |
| Oob lineup/VCM/brand mirror in a Downlink station view | Show source revision and observation time; distinguish current, stale, unreachable, unauthorized or expired credential, and incomplete mapping. A dependent station action cannot silently assume a stale mirror is current. Downlink's own Console design must name which actions are blocked and how operators refresh or recover. |
| Proposed Oob `upstream-report` in a Downlink reporting view | Show period and received file identity; distinguish pending or missing month, incomplete CSV/XML pair, received and parsed, duplicate, and failed parse. An operator must be able to tell receipt state from Oob's report-generation state. |
| Downlink producer state for Oob's proposed widget | Publish catalogue revision or observation time so Oob can show current, stale, unreachable, unauthorized, and incomplete data. PPV purchase or graphics import must revalidate source identity before Oob makes a local write; if that read cannot complete, the local action is unavailable. |

These are communication and UI requirements, not statements that either Console view or API exists. Downlink's Console layout, station-action policy, and implementation timing require a separate Downlink decision. Oob's Console implementation follows its own API-first gate process.

## Reconciliation and evidence before build

1. The Downlink architect and Oob architect agree on the producer/consumer table, field-level versions, source identities, manifest and blob resolution, and parity across all three authorized library/listings transports. Record matching revisions in both repositories.
2. Pin read credential provisioning and rotation, source revision and observation-time semantics, stale thresholds, retry behavior, and the local actions blocked by missing current data. Do not invent a write path to solve a read failure.
3. If the Oob `upstream-report` proposal is accepted, specify its file schema, period and receipt identity, duplicate behavior, and the exact CSV/XML pair and path in both contracts. Until then, treat the reporting row above as proposed.
4. Use self-authored fixture records and redacted credentials. Capture each direction and transport under the applicable project's wire-as-oracle rules. A mockup or passing unit test cannot promote a proposed wire shape to observed interoperability.

No box-visible, program-feed, or cross-repo transport behavior is claimed by this note.

## Proposed bilateral v1 record contract

This section is a **proposed field-level agreement** for Oob and Downlink to
review together. It refines the candidate projections above, without
changing Downlink's accepted four logical contracts. It does not assert that
the fields, transport parity, or Console surfaces have been implemented or
observed. The corresponding Oob note is [PR #182](https://github.com/OnTheStruggleBus/oob-system/pull/182);
the version recorded here must be checked against that PR's final head before
either side builds.

### Publication envelope and identity

The following names and types describe a normalized record model, independent
of whether a binding uses JSON/HTTPS, file-drop/rsync, or FTP. Each library or
listings publication has one `SnapshotEnvelope`:

| Field | Type | Meaning |
| --- | --- | --- |
| `schema_version` | string, proposed value `console-comms/1` | Names this projection schema, separately from the accepted wire's transport version. |
| `source_revision` | nonempty opaque string | One stable revision for a complete publication; corresponds to the existing `library_etag` or `listings_etag` for its respective wire. |
| `generated_at_utc` | RFC 3339 UTC timestamp string | Source publication time, not Oob's receive time. |
| `complete` | boolean | `false` means a partial or interrupted publication, unsuitable for any purchase or import. |

A receiver must not combine records from different `source_revision` values
within one wire snapshot. The two wires may advance independently, and their
ETags are never assumed equal. File-drop/rsync and FTP require staged,
manifest-last visibility so a receiver never sees a half-written snapshot.
Exact manifest filenames, directory layout, URL paths, and compatibility
policy remain bilateral decisions.

Identifiers are opaque, nonempty strings; their spelling does not encode
station, channel, customer, or package details. Downlink keeps identifiers
stable across a rename or reschedule. A replacement occurrence or package
gets a new identifier or version as specified below. No box identifier,
subscriber record, or credential is part of these publications.

### Listings projection: station and PPV

The accepted listings fields remain. The proposed projection adds these
records within the **existing listings-feed wire**:

| Record | Required fields and types | Optional or nullable fields |
| --- | --- | --- |
| `Station` | `station_id: string` (immutable Downlink identity), `channel_id: string` (Oob lineup mapping key), `display_name: string` (nonempty) | `callsign: string or null` |
| `Listing` extension | Existing `channel_id: string`, `program_id: string`, `start_utc`, `duration_s`, title and parental fields, plus `station_id: string` | `ppv_event_id: string or null`; null for a non-PPV listing |
| `PpvEvent` | `ppv_event_id: string` (immutable occurrence identity), `station_id: string`, `channel_id: string`, `program_id: string`, `start_utc: RFC 3339 UTC string`, `end_utc: RFC 3339 UTC string`, `purchase_open_utc: RFC 3339 UTC string`, `purchase_close_utc: RFC 3339 UTC string`, `status: one of scheduled, open, closed, cancelled` | none in v1 |

The `callsign` and `ppv_event_id` keys are present on every applicable
record, with explicit null when absent; no transport may omit either key.
The `PpvEvent` identity binds one event occurrence to one listing and its
station/channel mapping. A reschedule or cancellation changes the source
revision and is visible to Oob. Before writing a local purchase-on-behalf
`invoice_line`, Oob rechecks the selected `ppv_event_id`, revision,
timing, purchase window, and status against a current **complete** listings
snapshot. The exact purchase-window authority and mapping cardinality need
an owner decision before this projection becomes an accepted schema.

### Library projection: graphics and Prevue assets

The accepted library fields remain. The proposed typed catalogue entry in
the **existing library/metadata wire** is:

| Field | Type and meaning |
| --- | --- |
| `item_id` | Existing nonempty opaque library identity. |
| `asset_kind` | `theme_pack` or `prevue_asset`; this is a catalogue discriminator, not a new wire. |
| `version` | Nonempty string identifying this immutable content revision. |
| `provenance` | Nonempty source/provenance description. |
| `license_ref` | Nonempty reference to the recorded license or self-authored asset declaration. |
| `manifest_ref` | Opaque reference resolved through the selected library transport. |
| `manifest_sha256` | Lowercase 64-character hex SHA-256 of the manifest bytes. |
| `blobs[]` | Nonempty array of `{role: string, ref: string, sha256: lowercase 64-character hex string, size_bytes: u64 (nonnegative integer), media_type: string}` entries. |

Oob's accepted [ADR-013 theme-pack format](https://github.com/OnTheStruggleBus/oob-system/blob/dev/docs/ADR-013%20%E2%80%94%20Theming%20System%20and%20Pluggable%20Prevue%20Backends.md)
governs pack contents. This entry's Downlink catalogue indexing, adoption,
manifest/blob resolution, and transport remain proposed. Oob must validate
the manifest and blob digests, the pack format, and the current
`item_id`+`version`+`source_revision` before its own import writes.
A cached or incomplete library snapshot can be displayed as stale, but
cannot authorize that import.

### Oob mirror and conditional report

For the accepted read-only Oob mirror, the proposed response envelope on
`GET /lineup`, `GET /vcm`, and `GET /brand-skin/slot` has
`plant_revision: nonempty opaque string` and
`observed_at_utc: RFC 3339 UTC timestamp string`. Downlink's station
view must use one matching `plant_revision` **and** `observed_at_utc`
across all three resources as one plant snapshot before treating a mapping
as current. A read-only server-held binding
credential accesses the mirror; its provisioning, rotation, freshness
threshold, and which Downlink station actions block on stale data remain
open. An offline cached mirror is not an alternate current authority.

If Oob [PR #181](https://github.com/OnTheStruggleBus/oob-system/pull/181)
integrates its **proposed** outbound `upstream-report` file/rsync wire,
the logical CSV/XML transfer envelope should carry
`report_id: nonempty opaque string`, `period: YYYY-MM string`,
`schema_version: string`, `generated_at_utc: RFC 3339 UTC timestamp string`,
`csv_sha256: lowercase 64-character hex string`, and
`xml_sha256: lowercase 64-character hex string`. How that envelope is
serialized alongside the two files remains open; the digests must not
be embedded in the bytes they hash. Local Downlink receipt metadata
retains both digests and records `received_at_utc` and
`parse_state: received | parsed | duplicate | failed | conflict`.
The same `report_id` with the same pair of digests is idempotent; the
same ID with different digests is a conflict. A receipt is Downlink-local
and never acknowledges by mutating an Oob report or billing row. Exact
CSV/XML rows, NCTA-style XML shape, paths, and report compatibility
policy remain open. This conditional paragraph does **not** accept a
fifth Downlink seam contract.

### Auth, presentation, and evidence

Oob Console reads a restricted `oob-dac` projection of the existing
three-transport `oob-guide` library/listings consumer. It never calls
Downlink directly. Transport credentials remain server-side by reference;
the browser receives neither a Downlink token nor an authenticated URL.
Downlink Console reads the Oob mirror using its own server-held read
credential. Both Consoles distinguish current, stale, unreachable,
unauthorized, and incomplete data. A stale catalogue may be displayed
with its source revision and observation time, but dependent local
purchase/import actions require a current complete snapshot. Downlink's
station-action policy and both sides' retry/freshness thresholds remain
design decisions.

Interoperability evidence still requires self-authored fixtures and
redacted transcripts for a regular and a PPV listing, reschedule and
cancellation, a theme pack and Prevue asset, all three library/listings
transports, stale and unauthorized reads, digest mismatch, and a missing,
duplicate, or conflicting report half. No fixture or capture has yet
promoted this proposed projection to verified wire behavior.
