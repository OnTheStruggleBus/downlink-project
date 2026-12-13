# Downlink architecture sessions

Session notes frame decisions before an ADR is proposed. A session records known constraints, options, evidence needed, and owner questions; it does not accept an ADR or pass a gate. The [station-side seam contract](../seam-contract.md) is the starting boundary.

| Session | Focus | State |
| --- | --- | --- |
| [001 — Station runtime and authority](001-station-runtime.md) | Station write path and first seam vertical slice | Direction chosen; ADR proposed |
| [002 — Program-feed continuity](002-feed-continuity.md) | Restart hold, worker lifetime, and recovery | Open |
| [003 — Architecture scope and dependency order](003-roadmap-scoping.md) | Four-wire integration dependencies and sponsor decisions | Scoping input |
| [004 — Adversarial seam recovery and HD proof boundaries](004-adversarial-seam-recovery.md) | PAT/PMT experiment, four-wire evidence, HD continuity and receiver paths | Proposed correction |
| [005 — Oob merged proposals and Downlink issue disposition](005-oob-merged-proposals.md) | Exact-revision Oob merge comparison and remaining seam choices | Open cross-repo decision |
| [006 — Accepted Oob SD seam and remaining evidence](006-accepted-sd-seam.md) | Accepted sentinel design versus unverified wire and HD proposals | SD design accepted on Oob; bench pending |
| [007 — Oob PR #178 cross-repo theme and Console review](007-theme-pack-pr178.md) | Proposed theme interchange, Prevue placement, Console names and ownership | Proposed extension; joint design pending |
| [008 — Joint theme and asset v1 acceptance review](008-theme-asset-v1-review.md) | Oob architect/PO findings, owner-selected wrapper, and design acceptance | Design accepted; integration evidence pending |

The [roadmap](../../roadmap.md) and [period research](../../research/2001-station-operations.md) now prioritize media readiness, timebase, Master Control, stream building, and the monitored uplink handoff within the one-channel design. Candidate later topics include wider source-format ingest, sideband publication across HTTPS, file-drop, and FTP, station Console, graphics, and multi-channel scheduling. These are session topics, **not assignments of ADR-001 through ADR-005**. The ADR sequence will follow actual decisions.
