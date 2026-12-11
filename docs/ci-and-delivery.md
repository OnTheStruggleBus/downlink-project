# CI and delivery status

- **State:** Initial bootstrap checks only; no delivery pipeline or gate disposition
- **Governing:** [AGENTS.md](../AGENTS.md) §10 and [ADR-000](ADR-000-bootstrap.md)

GitHub Actions runs [the Rust workspace workflow](../.github/workflows/ci.yml) on pull requests, pushes to `main`, and manual dispatch. It uses stable Rust and runs the three bootstrap checks: `cargo fmt --check`, `cargo check --workspace`, and `cargo test --workspace`. The workflow has read-only repository permission and does not use station credentials, lab hardware, or a feed output. The same commands can be run locally.

Passing CI proves only that the workspace formats, compiles, and passes its local tests. It does not pass G0, accept ADR-001, prove the Oob seam, or establish box/receiver compatibility. The [roadmap](roadmap.md) and [board](board.md) identify the capture and review work still needed.

There is no deployable station process or approved release target yet, so no CD job is configured. A future Downlink decision must define build artifacts, version pinning, deployment environment, rollback, credential handling, and the isolated lab boundary before automated delivery. AGENTS.md also defers pinning the toolchain and adding mdBook/link checks as gate requirements to a later decision; they are not silently treated as G0 criteria here.
