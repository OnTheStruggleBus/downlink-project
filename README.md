# Downlink

Downlink is the station side of a 2001–2005 cable television lab. It plans and plays a channel: media intake, library and schedule state, Master Control events, timed program-feed production, and station operations. Its sister project, [Oob](https://github.com/OnTheStruggleBus/oob-system), owns the cable plant, downstream transport tables, RF output, and box-facing guides.

The goal is a reproducible, closed-lab station chain that can serve both SD and HD experiments, including named retired hardware. **This repository is still a buildable scaffold and a scoped work queue.** The crates do not yet run a station or produce an interoperable feed. The first Downlink gate, G0, remains open.

## What is in scope

The [roadmap](docs/roadmap.md) starts its vertical proof with one channel and targets independent operation for one to five configured channels in version 1, with a roster-driven model that can scale beyond five after capacity validation. Each channel has its own brand profile, extensible genre/template, schedule, bumper placements, interruption schedule, and transcoding pipeline; five-channel support requires measured capacity evidence. The first design work prioritizes media readiness, timecode and stream clocks, Master Control cue/take and as-run events, a monitored logical uplink handoff, and evidence for the four cross-repo flows. A proposed [station runtime ADR](docs/ADR-001-station-runtime.md) describes a single station write authority and an independent feed worker that can finish an item or take a staged fallback through a control restart; it awaits owner disposition.

SD and HD are product targets. The accepted Oob input contract currently covers **SD 480i only**. HD profiles, early HD DCT boxes, and standalone clear-QAM receivers need separate designs and isolated captures. Channel-scoped interruption schedules are in the initial station model; graphics/audio break-in execution remains later MCR-2/3 work. Later work also includes named retired-device adapters and a defined EAS hardware boundary. Oob retains cable-wide EAS and plant control. See the [HD and hardware proposal](docs/architecture/hd-hardware-seam-proposal.md) for the proposed split.

## Downlink ↔ Oob boundary

| Flow | Authority | Current contract |
| --- | --- | --- |
| Program feed | Downlink produces; Oob validates and muxes | UDP/GigE, 188-byte MPEG-2 TS packets, PAT and elementary PES/PCR PIDs. The accepted SD input has no PMT/CAT/SI; Oob builds downstream tables. |
| Library metadata | Downlink writes; Oob reads | Versioned, read-only records over JSON/HTTPS, rsync file drop, or FTP. |
| Listings | Downlink schedules; Oob reads | Versioned, read-only schedule records over an independently selected one of the same three transports. |
| Lineup mirror | Oob writes; Downlink reads | Read-only JSON/HTTPS lineup, VCM, and brand-skin slot metadata. |

The [station-side seam contract](docs/architecture/seam-contract.md) is the source for fields, transport choices, and ownership. Oob [accepted its SD-only ADR-006 and PAT-without-PMT note](https://github.com/OnTheStruggleBus/oob-system/pull/177) on `dev` at `ff8bcfc348460ff82645f9113dacf54235e3aad6`. That note sets the default no-payload PAT sentinel PID to `0x1FF9`. **Acceptance of the design is not a wire verdict:** the positive feed fixture, negative control, analyzer output, and Oob ingest capture remain open in [FEED-1](https://github.com/OnTheStruggleBus/downlink-project/issues/5). Oob's HD and standalone receiver ADRs remain proposed. [Session 006](docs/architecture/sessions/006-accepted-sd-seam.md) records the exact-revision reconciliation and remaining questions.

## Start here

1. Read [AGENTS.md](AGENTS.md), [ADR-000](docs/ADR-000-bootstrap.md), and the [seam contract](docs/architecture/seam-contract.md). For a cross-repo change, read the Oob documents at the revision being integrated.
2. Pick a scoped item from the [work board](docs/board.md) and its acceptance criteria in the [roadmap](docs/roadmap.md). The [role briefs](.github/agents/README.md) name owners and handoffs.
3. Keep design decisions and documentation with code. Record exact Downlink and Oob revisions for any seam work.
4. Run the workspace checks:

   ```sh
   cargo fmt --check
   cargo check --workspace
   cargo test --workspace
   ```

These checks currently compile a provisional station scaffold; they cannot establish Oob or receiver compatibility. Wire claims require reproducible fixture inputs, TS or transport captures, inspection results, and verdicts together under `lab/captures/` when experiments begin. Use self-authored or licensed media on an isolated lab path.

The [CI workflow](.github/workflows/ci.yml) runs these three bootstrap checks on pull requests and `main`. [Delivery status](docs/ci-and-delivery.md) records why no automated deployment is configured yet.

## Repository map

| Path | Purpose |
| --- | --- |
| [docs/SUMMARY.md](docs/SUMMARY.md) | Documentation book and navigation |
| [docs/roadmap.md](docs/roadmap.md) | Scoped sequence, acceptance criteria, and sponsor decisions |
| [docs/board.md](docs/board.md) | Work items and dependency holds |
| [docs/architecture/](docs/architecture/README.md) | Cross-repo seam, design proposals, and architecture sessions |
| [docs/research/](docs/research/README.md) | Period station and HD hardware research |
| [.github/agents/](.github/agents/README.md) | Nine Downlink role briefs |
| `crates/dl-dac/` | Station control-plane placeholder |
| `crates/dl-mux/` | Schedule DB and sideband assembler placeholder |
| `crates/dl-mcp/` | Master Control placeholder |

Downlink numbers its own gates from G0. Only Marshal or an authorized collaborator dispositions a gate or accepts an ADR. A merge does not pass a gate. No Console, physical RF path, or box-facing plant operation follows from the bootstrap alone.
