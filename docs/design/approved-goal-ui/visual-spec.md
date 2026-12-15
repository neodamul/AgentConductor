# Visual specification: light and dark

Authority: [approved design](README.md). Theme colors follow the existing
[design guide](../../design-guide.md); this specification changes the unified screen geometry
and explicitly allows the reviewed running-avatar pulse.

## Geometry at the reference size

All dimensions are logical CSS pixels in the documentation reference. Native implementations
must reproduce the visual proportions with their own scale-factor handling, not embed the HTML.

| Element | Size / treatment |
|---|---|
| App frame | 1180 × 800 inside the capture viewport; thin neutral outline, 10px outer radius |
| Titlebar | 52px high |
| Title brand column | Same width as the left rail; divider aligns with rail boundary |
| Left rail | 250px; 230px below 900px preview viewport, 190px below 600px |
| Right inspector | Up to 330px / 35% of shell; hidden by default; 1px left separator |
| Side-rail padding | 22px vertical / 18px horizontal; both sides identical |
| Header Goal title | Compact single line, 17px semibold, ellipsis and full-text tooltip |
| Header information row | Fixed 36px, never collapses when empty |
| Six step tabs | Number/title gap 7px; 36px high; three background-grouped desktop tab sets with integrated labels; no upper caption row |
| Rail/activity tabs | 29px high |
| Selected tab | Rounded upper corners, thin side outline, accent upper edge, open lower edge joining content |
| Step card | Neutral surface, thin outline; fixed header/footer; flexible scrolling body |
| Workspace / Goal section | 24px top padding; visible section division |
| Agent card | height follows content (no fixed height, no blank space; GitHub #1016); 8px radius; compact facts/actions |
| Agent avatar | 29px; 1.5px semantic status border |
| Task avatar | 28px compact container with 20px colored brand mark; inline status tags keep title space, same 1.5px semantic border |
| Quota hit box / graphic | 30px / 27px, two concentric rings |
| Titlebar hit boxes / SVGs | 32px / 18px; same vertical center and baseline across the cluster |
| Statusbar / its glyphs | 30px bar; 14px glyphs centered in 24px internal rows |
| Goal list row | 12px padding, 10px column gaps; compact, no deletion footer |
| Goal trash hit box / glyph | 26px / 18px; red, far-left column; folder glyph also 18px |
| Preview pager | 440px max, 40px high, fixed 32px arrow slots; normal flow below image |

Prepare/run/finish are grouped by one subdued background per set, not framed boxes or separate
label badges. Light backgrounds: `#dce5ef` / `#dce9df` / `#e9e1d2`; dark backgrounds:
`#22333c` / `#25342b` / `#363024`. Each background contains a 14px group icon (clipboard, connected task nodes, checked document) and steps
(1–3, 4–5, and 6) on a single 36px row. Keep the selected tab clear on the card surface.
Do not restore detached captions, group outlines, or a second group-label row.

The two side panels share background, spacing, separators, heading proportions, and control radii. The right "Task details" heading is a plain panel
title, not a tab: no accent edge, selected background, or tab-shaped border.
The inspector must look like a docked rail, not a floating modal or a different settings application.
No X/Close is present in the inspector. The titlebar toggle remains reachable while it is open.

## Typography

Use system sans: `-apple-system, BlinkMacSystemFont, Apple SD Gothic Neo, Segoe UI, sans-serif`.
Use system monospace for paths, hashes, task identifiers, and raw logs. No web-font dependency.
Use tabular numerals for percentages, counts, timings, and other aligned metrics.

| Text | Reference treatment |
|---|---|
| App name / version | 14px semibold / 10px secondary; version right-aligned before divider |
| Main Goal | 17px, weight 650 |
| Step title | 18px semibold |
| Rail title | 18px semibold |
| Selected left-rail tab | 12px, weight 650 |
| Right inspector title | Plain 18px heading, weight 650; no selected-tab styling |
| Section heading | 13–14px, weight 650 |
| Main body / compact metadata | 12–13px / 11–12px |

### Strict size scale (GitHub #432, measured from `preview.html`)

Text uses only these sizes: 10, 10.5, 11, 11.5, 12, 12.5, 13, 14, 16 (metric values, pager arrows), 17, 18px. Never 15, 19, 20, 22 or 26px, and no
control falls back to the browser default (16px / 13.33px): `button, input, select, textarea` inherit the page size.
Control heights: 22 (agent tool), 25 (workspace name), 26 (import actions), 27 (new Goal), 28 (Goal list), 29 (rail tab),
32 (titlebar icon), 33 (Browse, choice fields), 34 (step-card actions). Weights: 400 body, 500 idle tab, 650 selected tab / names / titles, 700 headings and eyebrows.
`tests/design_parity/typography.cjs` compares size, weight, colour, height, padding, radius and border of each control with the mock in both themes,
and asserts that no screen state shows text outside the scale.

Tab/header/list text that cannot fit stays on one line with ellipsis. Hover exposes the complete text;
accessible text must remain complete. Do not use clipped screenshots as evidence of preserved information.
Instructions, errors, confirmation warnings, logs, and evidence wrap or scroll instead of losing content.

## Color tokens

The same component uses the same semantic token in each theme. Theme changes must not move elements,
remove controls, change interaction, or change the meaning of status colors.

| Token | Light | Dark |
|---|---|---|
| Page / rail `--bg` | `#f2f2f6` | `#141a19` |
| Card / input `--surface` | `#ffffff` | `#1a2220` |
| Secondary `--surface-2` | `#ebebf0` | `#111716` |
| Quiet fill `--fill` | `#e6e6ec` | `#222c29` |
| Separator `--line` | `#dcdce2` | `#2a3431` |
| Strong separator `--line-strong` | `#c4c4cc` | `#3a4844` |
| Primary text `--ink` | `#1c1c1e` | `#dde6e1` |
| Secondary text `--soft` | `#606067` | `#8e9c96` |
| Titlebar `--bar` | `#e9e9ee` | `#0f1413` |
| Title text / divider | `#1c1c1e` / `#cfcfd6` | `#dde6e1` / `#2a3431` |
| Action `--accent` | `#0a66d8` | `#8cc9a8` |
| Action text `--accent-ink` | `#ffffff` | `#0f1a15` |
| Selected tint `--accent-soft` | `#e3edfb` | `#23382e` |
| Accent text | `#0a56b8` | `#a9dcc1` |
| Success text / fill | `#1f7a3a` / `#e3f3e8` | `#8cc9a8` / `#1f3328` |
| Warning text / fill | `#9a5a00` / `#fff1dc` | `#e2c06a` / `#3a2f1c` |
| Error text / fill | `#c4312a` / `#fdecea` | `#e07a6a` / `#3a2220` |
| Short-window quota / long-window quota | `#637d91` / `#9183a3` | `#91a6b6` / `#b0a1bd` |
| Information text / fill | `#2b5fa8` / `#e4ecf8` | `#8fbfdc` / `#1c2a33` |

Critical body/secondary text and primary/warning/error pairs must meet 4.5:1 contrast.
In particular, dark-theme sage buttons use dark text, not white text. Disabled primary controls
use secondary text on the quiet fill at full opacity. Do not use a quota percentage as cash balance.

All choice fields use the shared **anchored list**, never a separate assignment modal.
Field height is 33px, popup radius 8px, menu width 230–310px, and anchor gap 6px; clamp to the app
frame and open above when necessary. Use the same neutral surface, checkmark/tint, 12px text,
hover/focus treatment, and keyboard behavior in Workspace, roles/Fallback, inspector, and Settings.
The primary and fallback Agent/Model pairs are separated by a muted 18px right arrow.
Clickable buttons, icon buttons, links, and choice fields use a pointer cursor. Disabled controls
remain visibly disabled and use the normal cursor. No unrequested extra modal is introduced.

## Icons and surfaces

- Keep the existing app mark, coordinator chat SVG, and settings gear identity.
- Agent-list Claude Code/Codex avatars use pinned local color SVG brand assets (Claude Code orange, Codex blue/violet), not Cl/Cx initials or executable extraction.
  See `brand-icons/provenance.json` and its retained MIT notice. Task-list avatars share the same colored brand geometry at a compact size beside inline status tags.
- Menu: familiar three horizontal strokes. Left/right panel glyphs mirror which column they control.
- Update: downward arrow/download shape, before chat and settings in the right titlebar cluster.
- Use 1.6px strokes on the 24-unit SVG grid; align the graphics inside identical hit boxes.
- Titlebar buttons have transparent background/border at rest, quiet fill on hover/selection.
- Goal and Agent removal share the same red trash SVG path and stroke. Goal glyph: 18px;
  agent-card glyph: 13px in a 22px control, balanced with 11px surrounding tool text. No emoji.
- Agent card header: avatar, name block, quota ring and reorder handle share one vertical centre line. The ring (30px hit box) spans both text lines like the avatar; the reorder handle is a 10px x 20px dotted grip (four dot rows) centred beside the ring.
- Trash is the deliberate red exception; do not color unrelated actions red.
- Keep focus outlines visible. Active, hover, disabled, loading, error, and unsupported are distinct states.

## Status and motion

Green: running/completed. Yellow: waiting/needs attention. Red: failed/refused/blocked.
Only a running avatar border pulses (reference period 1.8s); completion is a steady border.
Keep the icon legible throughout the pulse. Status text is available on hover/focus/activation.
An attention badge signals unresolved decisions without adding a progress sentence to every card.
Honor reduced motion. Theme changes do not add motion or background polling.

Slide-overs use a short approximately 200ms translation inside the app frame; they may use a dim backdrop.
Focus must not scroll the clipped app container horizontally as the panel enters. Restore focus with
scroll prevention. A closing panel cannot leave an invisible blocker, and rapid reopen cancels its close timer.
The docked inspector does not slide and never dims or disables the work area.

## Full-window behavior and quota-window identity

Maximizing or entering fullscreen changes the available content area, not the logical sizes of
icons, 1.5px status borders, typography, hit targets, or rail spacing. Keep the left divider aligned
and the titlebar controls at their fixed sizes. Reflow the center; do not scale the entire UI.
The preview can exercise full available width/height with `?fullscreen=1`.

Outer/first quota window uses muted blue-gray; inner/second uses muted lavender-gray.
Use those same colors for the corresponding information-popup label dot and meter fill.
These are window identities, not success/error status. Always retain actual provider window names
and percentages, so color is never the only way to distinguish windows. Unknown/errors do not
borrow a successful ring value. The palette remains subdued in both themes.

## Theme operation and evidence

The existing Settings → Theme choice remains the production entry point; preserve saved preferences.
The reference supports `?theme=light` / `?theme=dark` and its Settings sample selector.
Reference images use the same viewport, crop, state, and layout for both themes.
See [gallery](gallery.html) for paired screenshots, including quota errors, dialogs, and the docked inspector.

No external fonts, network image hosts, new styling library, or runtime framework is needed.
The image set is documentation evidence, not an additional desktop process or app dependency.

## Evidence summaries

Review/result summaries are compact document metadata on one ruled line, not dashboard KPI tiles.
Use readable 14px labels with 16px semibold values, no separate card fill/radius and no oversized numbers.
The actual changed-file list, test evidence and lessons remain the main content.

Tab captions are left-aligned, including rail and activity tabs. Action buttons inside step cards
use leading 13px icons mapped to their action; existing icon-only controls are not doubled.
Draft selectors also use leading field icons, with the chevron kept at the trailing edge.
Icon updates follow actual control changes; do not add periodic polling.

The inner Activity / Changes and tests / Raw logs / Lessons tabs are content-width controls:
label width plus 12px padding on each side, left aligned, leaving unused width empty.
They may shrink with full-text tooltips when constrained; do not stretch them into equal columns.

Profile Edit uses a centered, neutral 560px dialog, fixed title/footer and a scrolling field body.
The executable field and Browse are explicit, without restoring the path to compact cards.
The active-run close dialog uses the same visual family (620px), with background continuation
as the focused primary action; Stop and Cancel remain clearly distinct secondary actions.
These are centered dialogs, not the docked task inspector or slide-over Settings.

Centered dialogs are measured against the app content frame, not the surrounding documentation
page. Keep their bounds and scrolling field body inside that frame; native dropdown popups stay
in the active modal interaction scope. Reference layout responds to resize events, never polling.

Expand/Collapse toggles (GitHub #1165) are icon-only: a bold 12px chevron on a solid 20px accent button (the height of the former text toggle), pointing right
when folded and rotated down when open, so every toggle reads as a control at a glance. The words "펼치기"/"접기" (Expand/Collapse)
stay as the accessible name and tooltip; buttons keep `aria-expanded`. This covers the Goal title, task instruction,
Goal list rows, plan rows, result sections, replan rows and integration verification rows. Result sections drop the
separate leading triangle, so each toggle shows one chevron. The rotation is instant under reduced motion.

### Standard centered popup regions

The title and Close button stay in the header. Put decision and dismissal buttons in the fixed
footer. Only the body scrolls when available height shrinks. Close follows the popup cancellation
path. See [Centered popups](../../design-guide.md#centered-popups).
