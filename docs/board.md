# Downlink work board — scoping draft

- **State:** [GitHub Project board](https://github.com/users/OnTheStruggleBus/projects/5); all items are Todo with the Readiness field below
- **Date:** 2026-12-11
- **Source:** [PO roadmap](roadmap.md) and [architect session 003](architecture/sessions/003-roadmap-scoping.md)
- **Gate:** G0 remains open. No item below implies gate passage or ADR acceptance.

Claim an item by recording the responsible role, exact Downlink revision, and any Oob revision used in its work record. Follow the acceptance criteria in the linked roadmap item. `dl-scrum` tracks claims and blockers; `dl-pm` checks gate and dependency fit. QA and architect review against exact revisions.

| Queue | Item | Lead role | Dependency or hold |
| --- | --- | --- | --- |
| Ready for scoping | [G0-1 — Pin four-wire contract](https://github.com/OnTheStruggleBus/downlink-project/issues/6) | `dl-architect` | Joint Oob review for any discrepancy |
| Ready for scoping | [G0-2 — G0 evidence packet](https://github.com/OnTheStruggleBus/downlink-project/issues/8) | `dl-qa` | TS and transport recipe input from dev roles |
| Ready for design | [ST-1 — Identifiers and revisions](https://github.com/OnTheStruggleBus/downlink-project/issues/4) | `dl-architect` | Sponsor selects publication direction before schema build |
| Ready for design | [MIR-1 — Oob lineup mirror](https://github.com/OnTheStruggleBus/downlink-project/issues/10) | `dl-architect` | Client behavior held on sponsor outage policy |
| Ready for bench planning | [FEED-1 — PAT without PMT](https://github.com/OnTheStruggleBus/downlink-project/issues/5) | `dl-dev-rf` | Oob ingest counterpart and isolated lab |
| Ready for design | [FEED-2 — Worker protocol](https://github.com/OnTheStruggleBus/downlink-project/issues/11) | `dl-architect` | Sponsor outage and ADR-001 disposition before build |
| Design dependency | [PUB-1 — Sideband layouts](https://github.com/OnTheStruggleBus/downlink-project/issues/9) | `dl-architect` | ST-1; joint Oob contract review |
| Build hold | [ST-2 — Station state](https://github.com/OnTheStruggleBus/downlink-project/issues/3) | `dl-dev-core` | ST-1 and sponsor scope |
| Build hold | [FEED-3 — Continuity capture](https://github.com/OnTheStruggleBus/downlink-project/issues/13) | `dl-dev-core`, `dl-dev-rf` | FEED-1, FEED-2, ADR-001 disposition |
| Build hold | [PUB-2 — Three transport publication](https://github.com/OnTheStruggleBus/downlink-project/issues/7) | `dl-dev-core` | ST-2, PUB-1 |
| Evidence hold | [INT-1 — Integration verdict](https://github.com/OnTheStruggleBus/downlink-project/issues/12) | `dl-qa` | Four reproducible captures and Oob responses |

Move a row only when its dependency and evidence state changes. Marshal or an authorized collaborator alone dispositions a gate. The GitHub Project's Readiness field mirrors this queue.
