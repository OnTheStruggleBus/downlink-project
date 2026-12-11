# ADR-000 — Bootstrap and decision pattern

- **Status:** Bootstrap record; architecture decisions open
- **Date:** 2026-12-10
- **Decider:** Marshal or authorized collaborator for later acceptance

## Context

Downlink starts independently from Oob. Oob's proposed ADR-006 and its seam design note describe the cross-repo boundary. Downlink's first commitment is the [station-side view of that seam](architecture/seam-contract.md), subject to explicit reconciliation if Oob changes its proposal.

## Bootstrap decision

Create the nine-role process roster, documentation book, and buildable placeholders for `dl-dac`, `dl-mux`, and `dl-mcp`. Number Downlink gates independently from G0. Number future ADRs from Downlink's own decisions; this record does not assign their subjects or copy Oob's decisions. Session 001 subsequently opened [proposed ADR-001](ADR-001-station-runtime.md).

## ADR pattern

Each future ADR records **Status**, **Date**, **Deciders**, **Context**, **Decision**, **Alternatives**, **Consequences**, **Evidence**, and **Open questions**. Start as Proposed, identify the owner disposition before changing to Accepted, and link affected seam revisions. Keep the decision and its documentation together.

## Open questions

Final crate boundaries, schedule storage, ingest pipeline, API versions, exact FTP manifest filenames, and later gate criteria require separate Downlink decisions and evidence.
