# AGENTS.md — Working rules for Downlink agents

Downlink is the station-side sister of [Oob](https://github.com/OnTheStruggleBus/oob-system). It owns station scheduling, library metadata, program-feed production, and station operations. Oob owns the plant and interactive box guides. Marshal is the project owner. This file governs *how* agents work; `docs/` records *what* Downlink builds.

## 0. Read first

Read [ADR-000](docs/ADR-000-bootstrap.md), the [station-side seam contract](docs/architecture/seam-contract.md), and the relevant role file in [.github/agents/](.github/agents/README.md). For cross-repo changes, also read Oob's ADR-006, `docs/architecture/downlink-seam.md`, `docs/facts.yaml`, and `AGENTS.md` at the revision being integrated. Oob's ADR-006 is proposed as of the bootstrap source revision; record changes to that contract explicitly.

## 1. Stage gates are the process

Downlink numbers its own gates from **G0**. Oob's G0, G0.5, and later gates do not transfer. The initial Downlink gate is G0: review the seam contract, a buildable workspace, and a plan for validating all four wires. Later gates and entry criteria require Downlink decisions; do not infer them from Oob milestones. Only Marshal or an authorized collaborator dispositions a gate. Agents prepare evidence and never self-pass or create `gate/gN` tags.

## 2. Evidence and the wire-as-oracle discipline

Mark wire behavior as proposed until a reproducible capture verifies it. Keep fixture inputs, stream or transcript captures, expected results, and verdicts together under `lab/captures/` when experiments begin. A valid program-feed claim needs a TS capture and PID/PCR/codec inspection; transport claims need JSON/HTTPS, rsync, and FTP transcripts. Do not claim Oob or box acceptance from unit tests alone.

## 3. Documentation is a build artifact

Change docs with code in the same commit. `book.toml` uses `docs/` as its mdBook source; keep [SUMMARY.md](docs/SUMMARY.md) and internal links current. Document every new cross-repo interface before implementation. Downlink facts live in [docs/facts.yaml](docs/facts.yaml); Oob facts remain Oob's authority for Oob-side constraints.

## 4. Repository layout and naming

`crates/dl-dac` is the station control-plane placeholder; `crates/dl-mux` holds schedule DB and sideband wire assembler placeholders; `crates/dl-mcp` is the Master Control placeholder. This bootstrap does not settle final crate boundaries. Use `dl-*` crate names. `docs/architecture/` holds contracts, `docs/` holds ADRs, and `.github/agents/` holds the nine role contracts.

## 5. Configuration, distribution and secrets

Downlink owns station configuration and schedule writes. It pulls Oob's lineup, VCM, and brand-skin slot metadata read-only. Oob pulls Downlink's library and listings records. Neither repo writes into the other's control plane. Keep credentials by reference and out of git. Do not commit broadcaster content, subscriber data, keys, box identifiers, firmware, or captures containing them. Demo content must be self-authored.

## 6. Reviews, findings, pull requests, and commits

Use conventional commits such as `feat(dl-mux): …` and `docs: …`. A feature PR includes scope, gate, ADR or design note, tests, wire evidence where applicable, and known gaps. QA reviews behavior and evidence; architect reviews boundary and document drift. Record findings and resolutions against the exact revision reviewed. Marshal or an authorized collaborator merges after required reviews and acceptance; a merge does not itself pass a gate.

## 7. Hardware safety and closed-plant discipline

Keep station test signals on the isolated lab path. RF output and box-facing plant operations belong to Oob and require its controls. Ingest tests use licensed or self-authored material. Do not route a Downlink fixture into an on-air or uncontrolled plant.

## 8. Technical constraints at the seam

The program feed is UDP/GigE MPEG-2 TS, 188-byte packets, with input PAT, video/audio PES in elementary PIDs, and PCR in the configured PID's adaptation fields. Downlink omits PMT/CAT/SI; Oob assembles its output tables. MPEG-2 MP@ML 480i and AC-3 192–384 kbps or MP2 are the ingest pins Oob enforces. See [the seam contract](docs/architecture/seam-contract.md) for the binding and sideband records. Do not use Oob's OOB QPSK stream rate for Downlink's program feed.

## 9. Console and interconnect phasing

The station Console may host Art Director, Programming Director, and Master Control after Downlink decisions define them; these journey names remain provisional on the Downlink side. Oob retains VueGuide+ Studio, Prevue-style renderer, interactive guides, and its Trafficking overlay. Oob's narrow same-name applets do not take station scheduling, Master Control, or graphics-authoring authority. No Console implementation is authorized by this scaffold alone.

## 10. Toolchain

The bootstrap workspace uses stable Rust and Cargo. `cargo fmt --check`, `cargo check --workspace`, and `cargo test --workspace` are the initial checks. Pin versions and add mdBook/link checks in a later Downlink decision before treating them as gate requirements.

## 11. What agents must not do

Do not pass gates, tag a gate, accept an ADR on the owner's behalf, merge or approve your own work, claim capture-backed behavior without a capture, or silently import Oob's committed feature scope or gate state. Do not create numbered Downlink ADRs by renumbering Oob decisions.

## 12. Definition of done for an agent task

Report changed files, checks and evidence, unresolved decisions, and the next role handoff. A task can be complete while its gate remains open; say which status applies.

## 13. Role agents

The nine roles are `dl-architect`, `dl-pm`, `dl-po`, `dl-dev-core`, `dl-dev-rf`, `dl-dev-console`, `dl-qa`, `dl-scrum`, and `dl-expert`. Their source-of-truth briefs are in [.github/agents/](.github/agents/README.md). The roster mirrors Oob's roles, with Downlink ownership.

## 14. Agent-driven workflow

PO shapes an owner-authorized outcome; PM checks gate and dependency fit; architect writes a design note for boundaries and wire shapes; expert researches cited facts; the relevant dev builds; QA and architect review; the author fixes findings; PO accepts against criteria; scrum tracks flow; Marshal or an authorized collaborator merges and dispositions the gate. Where agents are used as roles, keep one role per run and hand off explicitly. A role brief cannot override this contract.
