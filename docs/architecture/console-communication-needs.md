# Downlink Console and Oob Console communication needs

**Status:** Proposed cross-repo design note, 2026-12-12. Marshal asked that both apps recognize their respective communication needs. This note is Downlink's producer and consumer view for bilateral review. It does not accept a new seam wire or schema, authorize a Downlink Console implementation, or claim captured interoperability. Downlink's [accepted SD seam](seam-contract.md) remains the authority for its four current logical contracts.

**Reconciliation baseline:** Downlink `main` `875c0eef4d05793d78ff89ba5f170270ba65e6e1`; Oob proposed [Console communication note, PR #182](https://github.com/OnTheStruggleBus/oob-system/pull/182), head `7bc6cb9acb50f7c7d1e7c69c73a869b55548f8c2`. Oob [PR #181](https://github.com/OnTheStruggleBus/oob-system/pull/181) proposes the Console widget and a fifth, Oob → Downlink `upstream-report` wire; [PR #179](https://github.com/OnTheStruggleBus/oob-system/pull/179) is the theme-pack boundary dependency. Their integration and any change to this accepted Downlink seam need explicit reconciliation. The proposed report is not part of the accepted four-contract Downlink baseline.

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
