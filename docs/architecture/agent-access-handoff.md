# Model Context Protocol station access — architect handoff

- **Status:** Proposed boundary and PM handoff; protocol and authorization choices open
- **Reviewed:** Downlink `de4bb72352231e263020b29f3a70274215a27b59` (draft [PR #31](https://github.com/OnTheStruggleBus/downlink-project/pull/31)) plus the PO's [AGENT-1–4 stories](../roadmap.md); Oob accepted SD seam at `ff8bcfc348460ff82645f9113dacf54235e3aad6`
- **Governing:** [ADR-000](../ADR-000-bootstrap.md), [proposed ADR-001](../ADR-001-station-runtime.md), [station-side seam](seam-contract.md), and [channel-template handoff](channel-template-handoff.md). G0 remains open.
- **Protocol research:** [MCP 2026-07-28 overview](https://modelcontextprotocol.io/specification/2026-07-28), [tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools), and [HTTP authorization](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization), read 2026-12-11. This revision is a design input, not the selected Downlink implementation version.

## Proposed internal boundary

Model Context Protocol (MCP) is an agent-facing adapter to Downlink's station authority. The existing `dl-mcp` crate means **Master Control** and does not become the protocol server by name. Read resources and tools should project authoritative station state with revision and freshness; draft/validate tools should produce inspectable proposed changes; commit tools should invoke the same station validation and transaction path as operator actions. No adapter writes Oob's lineup, VCM, plant, or RF control plane. The feed worker consumes approved plans and never receives template edits or independent schedule-write authority. Final crate placement is open.

Discovery, draft, and commit must be separate capabilities. A draft is not on air. A commit must identify the actor, intended channel(s), base revision, validated draft, and request identity; the station authority must reject stale or unauthorized changes before mutation. Repeated requests and uncertain timeouts need a durable result lookup, so an agent can distinguish committed, rejected, and pending worker acknowledgement without repeating an on-air action. The audit record needs actor/client identity, action, target, input revision, outcome, resulting revision, and relevant acknowledgement. Tool descriptions, resources, and errors must not expose credentials, protected media, subscriber data, or secrets.

## Decisions before implementation

1. **Sponsor and PO:** Name initial agent users and workflows, which actions require an operator review or explicit approval, whether any automated on-air take is allowed, and which clients may see station metadata. The protocol's [tools guidance](https://modelcontextprotocol.io/specification/2026-07-28/server/tools) describes model-invoked tools and recommends a user ability to deny invocations; Downlink must select its own enforceable policy.
2. **Architect and sponsor:** Select supported MCP revision(s), local versus remote transport, credential source, identity binding, capability scopes, and deployment boundary. The current [MCP authorization specification](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization) defines HTTP-based authorization and distinguishes stdio credentials; it does not choose Downlink's transport or identity provider. A remote HTTP design needs a field-level auth and failure contract before build.
3. **Architect with station owners:** ST-1, MEDIA-1, TPL-1, and CH-1 must define authoritative read models, template provenance, channel roster, revision checks, and readiness evidence. MCR-1 and FEED-2 must define the commit-to-worker acknowledgement boundary. Agent operations must use those same rules, including per-channel failures and restart reconciliation.
4. **Architect with Oob counterpart:** Internal MCP access does not change the accepted SD seam or add a fifth Downlink–Oob wire. If an agent-facing field is later published in library/listings or changes the program-feed binding, document and review a cross-repo seam amendment first. Oob's accepted SD design still lacks capture; HD and receiver policy remain proposed.

## PM card disposition

| Story | Proposed readiness | Main dependency or hold |
| --- | --- | --- |
| AGENT-1 — station agent access contract | Design ready | Sponsor workflow, approval, identity and transport choices; ST-1, TPL-1, MCR-1, FEED-2 interface review |
| AGENT-2 — read-only station discovery | Build held | AGENT-1, ST-1 and authoritative read models; exact-revision client transcripts |
| AGENT-3 — draft and validate | Build held | AGENT-1, TPL-1, ST-2, MEDIA-2 and sponsor editing scope; no committed state change on failure |
| AGENT-4 — authorized commit and observe | Build/evidence held | AGENT-1–3, station transaction, MCR-1, FEED-2 and sponsor authorization policy; retry/restart proof |

`dl-pm` can add linked planning cards with these holds. `dl-po` owns the user workflow and approval criteria; `dl-architect` owns the access design and boundary review; `dl-qa` owns independent client, authorization, stale-revision, retry, and restart evidence. This note does not accept ADR-001, pass G0, or claim MCP compatibility.
