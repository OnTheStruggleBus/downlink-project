# Downlink

Downlink is the station-side sister of [Oob](https://github.com/OnTheStruggleBus/oob-system). It owns station scheduling, library metadata, and program-feed production; Oob owns the cable plant and interactive box guides.

## Current state

This repository is at bootstrap. Its first cross-repo commitment is the [station-side seam contract](docs/architecture/seam-contract.md): Downlink produces a program feed, library metadata, and listings; it reads Oob's lineup and VCM mirror. The wire shapes and ownership are documented, while interoperability captures and implementations are still pending. Downlink numbers its own gates from G0. [ADR-001](docs/ADR-001-station-runtime.md) is proposed; ADR-002 through ADR-005 remain unassigned.

The current [scoping roadmap](docs/roadmap.md), [work board](docs/board.md), and [period station-operations research](docs/research/2001-station-operations.md) identify one-channel seam work, media and timing priorities, and decision holds. They do not disposition G0 or ADR-001.

## Repository map

| Path | Purpose |
| --- | --- |
| [AGENTS.md](AGENTS.md) | Working rules and independent gate process |
| [.github/agents/](.github/agents/README.md) | Nine station-side role briefs |
| [docs/ADR-000-bootstrap.md](docs/ADR-000-bootstrap.md) | Bootstrap record and future ADR format |
| [docs/architecture/seam-contract.md](docs/architecture/seam-contract.md) | First station-side seam commitment |
| [docs/architecture/sessions/](docs/architecture/sessions/README.md) | Open architecture discussions and decisions to resolve |
| `crates/dl-dac/` | Station control-plane placeholder |
| `crates/dl-mux/` | Schedule DB and sideband wire assembler placeholder |
| `crates/dl-mcp/` | Master Control placeholder |

## Build checks

With Rust and Cargo installed, run:

```sh
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
```

These crates currently compile as placeholders; passing checks does not establish wire compatibility. Read the [documentation book](docs/SUMMARY.md) before implementing a boundary or protocol change.
