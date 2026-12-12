# Joint theme and asset pack contract, version 1 draft

- **State:** Owner-directed Downlink draft for Oob adoption; cross-repo review and acceptance pending. It does not add a G0 wire or authorize a Console applet.
- **Source:** `contracts/theme-pack/v1/` in this repository. Oob should consume an exact Downlink commit, then record the adopted schema version and revision in its seam note. A branch name alone is not a stable pin.
- **Oob baseline:** [ADR-013 and its seam note at merged PR #178](https://github.com/OnTheStruggleBus/oob-system/commit/9d436b0ba17dd858af1f198e40ac9902ccb766b1). This draft keeps `theme.json`, `assets/`, `slides/`, `metadata.pack_kind: "theme"`, named asset roles, surface bindings, and the optional callsign slot.

## Decision proposed

A theme pack is a directory. Its root contains `theme.json`; payloads live under `assets/` and `slides/`. `theme.schema.json` validates the manifest, and `slide.schema.json` validates each slide sidecar. `schema_version` identifies the interchange shape; `metadata.version` identifies the pack content revision; `metadata.generator_version` identifies the Oob generator that produced it, when applicable. All three are separate. The only schema version this directory defines is `1.0.0`.

The shared layer contains identity, palette, typography, a complete payload inventory, semantic assets, slides, and bindings. A file entry records the SHA-256 digest of the exact file bytes and its media type. An asset has a stable ID within the pack, an origin and license, role tags, and media properties. Raster assets carry dimensions, pixel aspect, scan order, and alpha. Video assets additionally carry frame rate, frame count, and audio codec (`"none"` if silent). The consumer determines actual playability for its own output profile; a pack does not assert it is ready to air.

`slides/` contains PNG images and same-stem JSON sidecars; `slides/aesthetic.json` is optional. Each sidecar declares a content type, duration in frames, and the matching image asset. A still's `duration_frames` is a presentation intent, so the target profile must supply the frame rate. `aesthetic.json` can state a claimed palette profile, fonts, interlace, and scanline intent; validation checks its shape, not rendered fidelity. The `slides` catalog references every sidecar explicitly.

Oob's ADR-013 currently describes `backend_hints` as a top-level manifest section. Under this joint draft, Oob moves that section into `extensions.oob.backend_hints`; its firmware, box OSD, and Console shell fields also belong in `extensions.oob`. Existing Oob-only packs need an explicit migration when Oob adopts v1. Oob's three planned sample packs should be regenerated or migrated and validated against the pinned Downlink revision.

Bindings map a `(surface, role)` pair to an asset ID. The ID, not the filename, is the reference. Producers may add surfaces and roles; consumers ignore bindings they do not implement while preserving them on export. The shared contract imposes no Downlink obligation to render Oob's boot, box OSD, Console, or Prevue targets. Those renderer rules and backend hints belong under `extensions.oob` and are validated by Oob. Downlink may carry this object without interpreting it. A Downlink-specific object may live under `extensions.downlink`; neither extension can override shared fields. No common field selects a Prevue backend or bundles a Chromium image.

## Validation and roundtrip

Both sides validate the manifest and sidecars against this versioned schema and apply these additional package rules before import:

1. Every inventory path is a regular file under the pack root. Reject absolute paths, `..`, symlinks, unexpected files, duplicate paths (including case-fold collisions), and hash mismatches. `theme.json` is excluded from the inventory. File media type must match its payload and role; the consumer checks actual decodability. SVG consumers must block scripts and external resource loads before rendering.
2. Asset IDs, slide IDs, file paths, and each `(surface, role)` binding are unique. Every asset path, sidecar, aesthetic path, and referenced asset ID resolves. Each slide's image is PNG under `slides/`, with a same-stem `.json` sidecar and raster technical fields. Sidecar IDs and image IDs agree with the manifest.
3. A producer preserves unknown namespaced `extensions` objects and unrecognized bindings when opening and re-exporting a pack. It may update bytes, digests, versions, and known fields. If it cannot preserve an unknown section, export fails visibly rather than dropping data. Re-export must validate as a complete new pack. A consumer rejects an incompatible schema major and any invalid package before changing its local state; it reports which rule failed. Import application is atomic within that consumer.

The included `validate.py` checks the package invariants with the Python standard library. JSON Schema validation remains required for full shape checking; a consumer should use a Draft 2020-12 validator with `format` assertions enabled for `created_at`. The included example is self-authored and exercises the manifest and file inventory. Schema compatibility and roundtrip still need tests using Oob's generator output and Downlink editor output before either side claims interoperability.

## Authority and transport

Downlink authors station assets and exports a candidate pack. Oob owns Prevue rendering, firmware preferences, lineup, VCM, and plant state. Oob's authorized import path applies any Oob fields. A pack is not a write API between control planes. This directory format does not choose signing, distribution, or a transport for asset delivery to a running renderer. Those choices need a separate interface decision before implementation. This contract leaves the four G0 wires in [the station seam](seam-contract.md) unchanged.

## Options and consequences

The alternative was to let each repo evolve a private manifest and translate at import. That would require a lossy mapping for authoring roundtrips. A common versioned interchange gives Oob a concrete target to pick up and Downlink a stable export target. It also requires both sides to pin revisions, maintain validators, and review breaking changes together. A new incompatible shape goes in `v2/`; compatible additions require a schema revision and published fixtures, not a silent reinterpretation of `1.0.0`.

## Handoff

Oob architect and QA should compare this draft with ADR-013 and its generator/sample packs at the exact Oob revision above, identify any field migration, and adopt a pinned Downlink revision only after review. Downlink PO defines any Art Director outcome and timing separately; architect reviews the importer/exporter boundary; QA runs positive, negative, and actual generator roundtrip fixtures. Marshal or an authorized collaborator dispositions the cross-repo agreement. No gate or ADR is accepted by this note.
