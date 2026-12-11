# Downlink agent roster

These nine roles mirror Oob's role roster with station-side ownership. [AGENTS.md](../../AGENTS.md) is the shared process contract; each file here defines a role's scope and handoffs. Downlink gates and ADRs are independent of Oob's.

| Agent | Role | Owns |
| --- | --- | --- |
| `dl-architect` | Architect | Station boundaries, seam contracts, design review |
| `dl-pm` | Project manager | Downlink gates, dependencies, risks, decision ledger |
| `dl-po` | Product owner | Authorized outcomes and acceptance criteria |
| `dl-dev-core` | Core developer | `dl-dac`, `dl-mux`, `dl-mcp` and station services |
| `dl-dev-rf` | RF/bench developer | Isolated program-feed and modulator bench integration |
| `dl-dev-console` | Console developer | Station Console journeys and API clients |
| `dl-qa` | QA / verification | Wire captures, fixtures, regression evidence |
| `dl-scrum` | Scrum master | Claims, flow, blockers, gate logistics |
| `dl-expert` | Research desk | Cited standards and period station references |

Route a task to the owning role and name its next handoff. No Oob board state, workstream, or gate disposition transfers to this repo. For cross-repo decisions, the architect records both revisions and requests review on both sides.
