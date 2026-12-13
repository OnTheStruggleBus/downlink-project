# Session 008 — Joint theme and asset v1 acceptance review

- **Date:** 2026-12-12
- **Reviewed Downlink revision:** `83d9dd5a332ec620355b73860875839902cd4fab`, [PR #43](https://github.com/OnTheStruggleBus/downlink-project/pull/43)
- **Oob baseline:** PR #178 merged at `9d436b0ba17dd858af1f198e40ac9902ccb766b1`
- **Disposition:** Marshal explicitly accepted the v1 interchange **design** in this session after separate Oob architect and Oob PO role reviews reported no remaining design blocker. G0 was not dispositioned; implementation interoperability was not accepted.

## Review and resolution

The Oob architect and PO first flagged missing per-surface style semantics, promo rotation, portable slide timing, generator provenance, and the conflict between Oob's `community-pack.json` envelope and ADR-013's `theme.json`. The owner selected `theme.json` as the inner exchange document within an Oob-owned `community-pack.json` wrapper. The author added per-surface palette and typography mappings, role-checked bindings, ordered sequences, rational durations and video timing rules, preserved generator lineage, and the concrete wrapper/extract/rewrap layout. The architect and PO re-reviewed those changes and found no remaining design blocker.

At acceptance, the self-authored example passed the package validator. Negative checks covered digest and path failures, style and role references, generator provenance, binding/sequence conflicts, and video duration mismatch. JSON syntax and `git diff --check` passed. A full Draft 2020-12 schema validation run and an Oob generator → Downlink designer → Oob importer roundtrip were still outstanding then.

After the owner acceptance, an adversarial PR review found that the reference checker could report success for schema-invalid metadata or a video asset backed by SVG, and could read an unbounded asset into memory. The Downlink follow-up adds Draft 2020-12 shape validation, kind/media checks, streaming hashes, explicit import limits, and a CI job with negative tests. This local contract check does not establish the Oob generator → designer → Oob importer roundtrip.

## Handoff

Oob architect and PO update Oob ADR-011/013 and the seam note to describe the wrapper, typed `extensions.oob`, migration, and exact Downlink revision they adopt. Oob QA validates the three sample packs and captures a real roundtrip before an interoperability claim. Downlink PO separately scopes any Art Director implementation. The four-wire G0 evidence packet and gate status remain separate.
