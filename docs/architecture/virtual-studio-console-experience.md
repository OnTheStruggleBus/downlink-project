# Virtual studio Console experience brief

- **Status:** Proposed UI and interaction brief from sponsor direction; design only, no implementation or gate disposition.
- **Purpose:** Describe a navigable, room-based station Console that makes common Downlink workflows easy to find and operate.
- **Reference basis:** The sponsor's written request is the product direction. The attached Microsoft Bob, Task Gallery, and MSI room screenshots are visual references for room-as-navigation, labeled objects, and category areas only. Text inside the screenshots is not product copy or a requirement.

## Product experience

Present Downlink as a small virtual television studio with a classic desktop-app frame. Users choose a fixed room viewpoint, then click clearly labeled studio objects to open the matching tool or workflow. Rooms help people understand where a job belongs; they do not replace conventional menus, forms, tables, or keyboard navigation.

Use a warm, playful, Windows 95-era visual language: title bars, menu and toolbar chrome, compact status panels, beveled controls, simple illustrated equipment, and room scenes with readable labels. Borrow the cozy room navigation in the Bob references and the grouped task areas in the Task Gallery reference. Keep backgrounds restrained so the active controls, channel state, and warnings remain easy to read. Do not recreate any reference screen's wording or layout exactly.

## Global shell and navigation

Every viewpoint uses the same app frame:

- **Title bar:** Downlink, current station, and current room/view.
- **Menu bar:** `Station`, `Channels`, `Media`, `Schedule`, `Master Control`, `Back Office`, `Output`, `View`, and `Help`. Menu commands reach every workflow exposed as a room object.
- **Toolbar:** Text-labeled shortcuts for `Channels`, `Library`, `Rundown`, `Graphics`, `Transcoding`, `Master Control`, `Back Office`, `Output`, `Alerts`, and `Help`. Keep the toolbar visible in every room.
- **Channel selector:** Always-visible selector for the configured roster (one to five channels in v1). Each entry shows name, brand color or mark, and a text status. A selection change updates the room panels but does not silently change another channel.
- **Room strip:** Six fixed viewpoint buttons: `Studio`, `Control Desk`, `Stage`, `Master Control`, `Downlink`, and `Back Office`. Selecting one changes the camera/view preset, not the station state. No free movement, rotate, or walk controls.
- **Status bar:** Current channel, station revision/freshness where relevant, local feed state, Oob mirror freshness, active alert count, and a short contextual hint. Never infer receiver or Oob state from local send success.

The selected room is available by button, menu, keyboard focus, and browser/app history where supported. Switching rooms preserves the selected channel and any unsaved workspace draft. If a dialog is open, changing rooms does not silently discard it.

## Fixed viewpoints and object functions

### Studio — overview

The Studio is the default room and the spatial home screen. Use a front-facing wide view with a small stage, visible camera positions, two monitor screens, a control desk, a studio wall, and a side door/rack doorway labeled `DOWNLINK`. Do not place critical information only in tiny objects in the background.

| Visible object | Permanent label | Click action |
| --- | --- | --- |
| Stage and set | `STAGE` | Opens the Stage viewpoint. The room overview shows the set name and whether a preview is available. |
| Camera positions | `CAMERAS` | Opens camera/source selection in the Stage view. Shows camera name, source, and readiness; selecting one can send it to Preview only. |
| Preview monitor | `PREVIEW` | Opens the monitor workspace with the currently selected preview source and its status. |
| Program monitor | `PROGRAM` | Opens the program monitor and current channel output status. Its frame clearly says whether status is local, receiver-observed, or unavailable. |
| Control desk | `CONTROL DESK` | Opens the Control Desk viewpoint. |
| Studio wall | `SHOW WALL` | Opens the wall workspace with `RUNDOWN`, `SCRIPTS`, and `GRAPHICS` tabs. |
| Door/rack entrance | `DOWNLINK` | Opens the Downlink rack viewpoint. |
| Office door | `BACK OFFICE` | Opens the Back Office viewpoint for Oob mirror status and available reports. |

Keep object labels visible without hover. Hover, keyboard focus, and selection each use a clear outline plus a short hint. A click or Enter opens the same destination.

### Control Desk — operations

The Control Desk is a close, readable view of a classic broadcast desk with clearly grouped controls. It is the fastest place to inspect and coordinate channel operation.

| Desk object | Permanent label | Click action / contents |
| --- | --- | --- |
| Dual monitor bank | `PREVIEW` and `PROGRAM` | Shows distinct sources and states. Preview selection never changes Program. Program status includes the selected channel and the strongest available evidence label. |
| Channel panel | `CHANNEL` | Selects one of the configured channels and shows its branding, genre, schedule revision, and readiness summary. |
| Rundown panel | `RUNDOWN` | Opens the channel's schedule in a readable time-ordered list/grid with now/next, bumpers, interruption slots, durations, and conflicts. |
| Source selector | `CAMERA / MEDIA` | Chooses a camera, staged media item, bumper, or graphic for Preview. It reports missing/unready assets and does not add them to a committed schedule. |
| Output panel | `OUTPUT STATUS` | Opens the selected channel's output binding, local sender health, counters, and receiver evidence. Local health and receiver verification are separate rows. |
| Master Control panel | `MASTER CONTROL` | Opens the Master Control viewpoint with per-channel plan/worker status, event history, and separately authorized immediate-take controls. |
| Alert lamp/list | `ALERTS` | Opens actionable alerts with affected channel, source, time, and next safe action. Color is paired with an icon and text. |

Keep `PREVIEW` and `PROGRAM` persistent, side by side, and explicitly labeled. A change to Preview requires no station commit. Schedule, channel, or output-binding edits use reviewable drafts and existing station authority; the desk does not present a preview action as a commit or take.

### Stage — set and cameras

The Stage is a closer fixed view of the set. It helps a user select what to preview and understand the relationship between a scene, camera, and scheduled content.

- Click a camera pedestal to open a labeled camera card with source name, simulated/connected status, and a `Send to Preview` action.
- Selecting a set or scene opens its channel graphics and staging workspace; it does not change the active Program source.
- A visible `ON PROGRAM` marker appears only when supported by an actual Master Control/as-run record. A staged, queued, or previewed scene uses different labels.
- Missing camera, asset, or device information shows `Unavailable` or `Not connected`; do not draw a live-looking feed or invent telemetry.
- Use a `Back to Studio` control in addition to the fixed room strip.

### Master Control — output and event authority

Master Control is a separate fixed viewpoint for monitoring and explicitly authorized on-air actions. It is not the same workspace as schedule editing or the Downlink output-binding rack.

| Visible object | Permanent label | Click action / contents |
| --- | --- | --- |
| Channel status wall | `CHANNEL STATUS` | One card per configured channel: current plan revision, plan validation state, worker delivery/acknowledgement, local feed health, latest recorded as-run event, and source timestamp/revision where available. |
| Event console | `AS-RUN / EVENTS` | Append-only, time-ordered events with channel, plan revision, event type, source, time, and evidence state. Planned, worker-acknowledged, and as-run states are distinct. |
| Take control | `REQUEST TAKE` | Starts a separate Master Control authorization/confirmation flow. It is never part of `Commit Schedule` or `Add Stream`; when unavailable, show the reason and current authorization state. |
| Recovery panel | `RECONCILE` | Opens the documented worker/outcome lookup and recovery workflow. It shows whether station state committed before offering retry and does not repeat an uncertain action automatically. |

Program/preview monitors remain visible. A `REQUEST TAKE` confirmation names the channel, source, current plan/output state, and resulting action. Do not enable it based only on UI role text or a local feed indicator; the station authority must enforce its separate authorization. The UI labels any result using actual Master Control/as-run evidence and never invents an on-air event.

### Back Office — Oob information and reports

Back Office presents read-only information shared by Oob and report receipts available to Downlink. Oob remains authoritative for its lineup/VCM/brand-slot and any report it generates. Back Office has two always-labeled tabs: `OOB MIRROR` and `REPORTS`.

| Visible object | Permanent label | Click action / contents |
| --- | --- | --- |
| Oob connection card | `OOB CONNECTION` | Shows `CURRENT`, `STALE`, `UNREACHABLE`, `UNAUTHORIZED`, or `INCOMPLETE`; last successful observation; source revision; and a safe refresh/retry action where supported. |
| Lineup board | `LINEUP / VCM` | Read-only channel and virtual-channel mapping from Oob with revision, observed time, and missing/conflicting mapping details. No carrier-plan editor or plant command is present. |
| Brand-slot board | `BRAND SLOTS` | Read-only Oob brand-skin slot metadata and revision, distinct from each Downlink channel's branding. |
| Report ledger | `REPORTS` | Period list of Oob-shared reports with report identity, reporting period, generated/received times, schema, receipt/parse state, and duplicate/conflict status. |
| Report detail panel | `REPORT DETAIL` | Shows available aggregate PPV fee, per-package carriage, and churn results plus source period and file identities/digests. It does not expose subscriber rows or allow editing, billing writes, or acknowledgements back to Oob. |

The current accepted Downlink seam includes the read-only Oob `lineup`, `vcm`, and `brand-skin/slot` mirror. The monthly Oob `upstream-report` described in the [Oob development sync](oob-dev-sync-2026-12-26.md) is outside the existing Downlink four-wire G0/v1 baseline; the [Console communication note](console-communication-needs.md) records its proposed field and receipt model. The sponsor-directed Back Office report screen is designed for that information, but the Downlink source and bilateral file/receipt contract must be brought into scope and reviewed before implementation. Until that source is enabled, show `REPORT FEED NOT CONFIGURED` with the scope/status link; do not fabricate rows or imply that a report was received. The screen design does not itself add a fifth wire, report parser, or Oob writeback.

For the mirror, present source revision and observed time on each section. If lineup, VCM, or brand metadata disagree or were observed at different revisions, mark the mapping `INCOMPLETE` or `STALE` instead of presenting a false unified current view. For reports, distinguish `EXPECTED`, `NOT RECEIVED`, `PAIR INCOMPLETE`, `RECEIVED`, `PARSED`, `DUPLICATE`, `FAILED`, and `CONFLICT`. A receipt is Downlink-local metadata, not proof that Oob generated a current report and never a write acknowledgement.

### Downlink — racks and stream setup

The Downlink view uses a small rack alcove inspired by home-lab equipment. Rack bays represent channel program-feed output slots and optional lab receiver/monitor observations. Each bay has a large channel name, equipment role, and state label; it is not an unlabeled decorative cabinet.

| Rack object | Label | Click action |
| --- | --- | --- |
| Configured channel slot | Channel name and `PROGRAM FEED` | Opens that channel's output binding, profile, local sender health, and per-channel counters. |
| Empty output bay | `ADD STREAM` | Starts the Add Stream workflow for a Downlink program-feed binding. |
| Receiver/monitor bay | `LAB RECEIVER` plus `CONNECTED`, `SIMULATED`, or `NOT CONNECTED` | Opens read-only receiver experiment observations when available. It never implies that Downlink manages QAM, a modulator, SEM, or plant controls. |
| Rack health strip | `RACK STATUS` | Summarizes local output slot state and visible alerts without combining different evidence sources. |

`ADD STREAM` means create a Downlink channel output binding. It does not mean configure RF, QAM, a modulator, or a physical receiver. The flow is:

1. **Choose channel:** Select an existing configured channel or create/configure one through the separate channel workflow. Display the channel's brand and current revision.
2. **Choose output:** Enter or select the lab network interface/source address, multicast destination, port, and channel PID binding fields required by the accepted seam. Show the target in a human-readable summary.
3. **Check compatibility:** Validate the configured channel profile and transport shape against the current accepted SD contribution seam. Show any unavailable or unverified dependency; do not offer HD or receiver-compatibility claims as accepted.
4. **Review:** Show channel, exact output binding, base revision, and any warnings. A user can go back without losing the draft.
5. **Add/commit:** Submit through the station authority and show the committed revision and local worker state. If operator approval applies to the mutation, collect approval before commit. Never imply successful receiver delivery from a successful local send.

After completion, the rack bay shows `CONFIGURED`, `LOCAL HEALTHY`, `DEGRADED`, or a more precise supported status. If no receiver capture exists, show `RECEIVER UNVERIFIED`; a receiver label changes to verified only for a named capture/run. Removal or binding edits are separate confirmed actions and identify the affected channel.

## Studio wall workspaces

Clicking the wall opens a conventional framed workspace rather than requiring the user to manipulate paper props.

- **Rundown:** Chronological schedule rows/cards with start time, duration, program identity, bumper placement, interruption entry, asset readiness, and revision. Show planned schedule separately from as-run history. Actions include `New Schedule Draft`, `Validate`, `Review Changes`, and `Commit`; each is labeled by its effect.
- **Scripts:** Channel or show notes with title, owner, revision, and links to rundown entries. Provide a clear read/edit state and preserve unsaved changes on room navigation.
- **Graphics:** Catalog of station-owned graphics and references with preview, channel applicability, provenance/license/readiness status, and add-to-rundown action. Do not show protected blob contents in the interface brief.

Tabs across the top are always labeled `RUNDOWN`, `SCRIPTS`, and `GRAPHICS`. The active tab is highlighted and named in text, not color alone. The workspace also appears in the conventional toolbar and menu.

## Shared interaction rules

- Every object has a visible label and a one-line purpose hint. Do not require exploration or hover to discover an operational function.
- Single click/tap or keyboard Enter opens the same panel or workflow. Do not require double-click, drag, or spatial precision for routine work.
- Clicking a navigation object opens a standard window/panel with a title, breadcrumb (`Studio > Control Desk > Rundown`), close/back control, and conventional form/table controls. Room art is a doorway, not a replacement for a usable form.
- Destructive or station-state changes show their target channel(s), affected resources, base revisions, and result before confirmation. A multi-channel change identifies its all-or-none behavior. Do not treat selecting a channel or sending a source to Preview as a commit.
- Use explicit source/evidence labels: `PLANNED`, `PREVIEW`, `LOCAL OUTPUT`, `RECEIVER OBSERVED`, `VERIFIED FOR RUN`, and `UNAVAILABLE` where applicable. Avoid an unlabeled generic green “live” lamp.
- Empty, loading, stale, failed, and unavailable states use text explanations and an actionable next step. Preserve drafts on transient errors and report whether a commit occurred before offering retry.
- The room scene may use illustrated/low-detail equipment; data remains in conventional high-contrast panels. Keep motion brief and optional, with a reduced-motion path.

## Keyboard, accessibility, and layout behavior

- The room strip and toolbar are reachable before scene objects in keyboard order. All scene objects with actions are keyboard focusable, have a visible focus ring, and expose the same accessible name and action as their visible label.
- `Enter` activates the focused object; `Escape` closes the topmost dialog/panel or returns to the prior room without discarding an unconfirmed draft. Do not assign hidden critical shortcuts.
- Icons always have text labels in the toolbar and on operational rack/desk controls. State, warnings, and channel identity never rely on color alone.
- Support text scaling and narrow windows by replacing the room canvas with a labeled object list plus the same fixed-view buttons when objects no longer fit. Core workflows remain identical; no feature is available only in the room illustration.
- Keep dialog focus contained while open, return focus to its launch object when closed, and announce validation, commit, and output-state changes in the standard status area.

## Primary navigation journeys

1. **Build a show:** `Studio → Show Wall → Rundown → New Schedule Draft → validate media and bumper placements → review channel/revision → commit`.
2. **Preview a camera or graphic:** `Studio → Stage → select camera/graphic → Send to Preview → Control Desk → confirm PREVIEW source`; Program remains unchanged.
3. **Add a stream:** `Studio → Downlink → empty bay labeled ADD STREAM → choose channel → configure output binding → validate seam/profile → review → commit → inspect local output status`.
4. **Observe a take or reconcile output:** `Studio → Master Control → select channel → inspect plan/worker/as-run state → review evidence → request a separately authorized take or open RECONCILE`.
5. **Review Oob information:** `Studio → Back Office → OOB MIRROR → inspect source revisions/freshness`; for a configured report feed, select `REPORTS → period → report detail` and review receipt state and aggregate values.
6. **Investigate a problem:** select the channel from any room → `Alerts` or `Output Status` → inspect source, revision, timestamp, and evidence level → follow the listed recovery action.

Each journey is available through the visible room object and the menu/toolbar. Room navigation never changes channel, schedule, or output state by itself.

## Scope and next handoff

This brief authorizes continued **design description only**. It does not authorize UI implementation, change the accepted SD seam, operate Oob plant/QAM/SEM, or claim receiver compatibility. The product owner should review the room map and Add Stream wording; the architect should confirm that desk/rack actions preserve the station/Oob boundary and existing approval rules; the designer/developer can then refine the screen layouts and visual assets before implementation is separately scheduled.

Next handoff: `dl-po` for workflow and naming review, then `dl-architect` for station/Oob boundary review, then `dl-dev-console` for an implementation estimate and component breakdown. No code is included in this design note.
