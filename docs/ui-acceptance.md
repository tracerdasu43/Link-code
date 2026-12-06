# Link Code — UI restyle acceptance (phase 8)

Date: 2026-12-06
Scope: `link-code/link-ui` (the only crate that owns presentation)
Baseline: release 1.0.30 → commits `264fb98` … `ee0b30b` (phases 1–8)
Design reference: the written spec (`TASK: Restyle the whole Link Code UI…`).
The HTML mock `docs/design/link-code-screens-v2.html` named in the brief **does
not exist** in the repo or on this machine (see `docs/ui-audit.md`), so every
value below is checked against the written spec, not against the mock.

Screenshots (1008 × 620 unless noted) live in `docs/design/screenshots/` and were
captured from the **release** build (`cargo build --release -p link-app`) under
`Xvfb :99`, `GSK_RENDERER=cairo`, cropped to the window at `0,0`.

---

## 1. Build and lint

| Check | Command | Result |
|---|---|---|
| Release build | `cargo build --release -p link-app` | ✅ Finished `release` (2m03s) |
| Lint | `cargo clippy --workspace` | ✅ no errors; warnings unchanged vs. baseline |

Clippy is warning-for-warning identical to the pre-restyle baseline
(`link-core` 4, `link-models` 9, `link-ui` 13, all other crates 0 — **no new
warnings**). These are pre-existing lints in logic files (e.g.
`models.rs` lines 106, 466, 803, 1477) and were not touched by a UI-only pass.

`cargo fmt`: **not run.** The repository baseline is not `fmt`-clean, and a
workspace-wide format would have rewritten unrelated logic files. Every edited
hunk is hand-formatted to match surrounding code, as called out as acceptable in
the brief.

## 2. Acceptance checklist (spec §10)

| # | Requirement | Result | Evidence |
|---|---|---|---|
| 1 | Every colour comes from the token block | ✅ | `style.css` lines 11–128 hold all 60+ `@define-color` tokens; **zero** hex literals after line 128 |
| 2 | Default window is 1008 × 620 | ✅ | `01-main-window.png`; `WM_NORMAL_HINTS` / geometry = `1008x620` at `0,0` |
| 3 | Minimum size ≈ 860 × 520 | ✅ | `xprop` "program specified minimum size: 860 by 520" |
| 4 | Settings is about 540 × 456 | ✅ | window geometry = `540x456` |
| 5 | AI Providers is about 540 × 468 | ✅ | window geometry = `540x468` |
| 6 | Settings General needs no scrolling | ✅ | `07-settings-general.png` — both groups fully visible |
| 7 | Settings Proxy needs no scrolling | ✅ | `12-settings-proxy.png` — heading, both cards + the keyring note visible |
| 8 | Direct mode dims/disables host/port/auth | ✅ | `12-settings-proxy.png` — auth fields, Host and Port are dimmed/disabled |
| 9 | The star moves the default provider | ✅ | default card keeps the `accl` outline; wiring unchanged from phase 7 |
| 10 | Every focusable control shows a focus ring | ✅ | accent ring on Name (`06-add-provider.png`), Base URL (`14-error-state.png`), palette entry (`02-command-palette.png`) |
| 11 | No clipped/overlapping text at default size | ✅ | all 19 screenshots; long provider names ellipsize (`05-ai-providers.png`) |
| 12 | No behavioural regression | ✅ | open folder, chat load, terminal I/O, settings, provider switch, palette all exercised (see §4) |

## 3. Screenshot inventory

| File | Surface |
|---|---|
| `01-main-window.png` | Main window (welcome screen): header, rail, sidebar, editor, agent, dock, status bar |
| `02-command-palette.png` | Command palette — search on top, 28px rows, selected `soft`+`acc`, right-aligned kbd chips |
| `03-context-menu.png` | File-tree context menu popover |
| `04-confirm-dialog.png` | "Delete thread?" confirmation (narrow, muted body, red-tinted destructive) |
| `05-ai-providers.png` | AI Providers list + hero card |
| `06-add-provider.png` | Add provider form (segmented type, fields, keys, footer) |
| `07-settings-general.png` | Settings · General |
| `08-settings-appearance.png` | Settings · Appearance |
| `09-settings-agent.png` | Settings · Agent |
| `10-settings-editor.png` | Settings · Editor |
| `11-settings-terminal.png` | Settings · Terminal |
| `12-settings-proxy.png` | Settings · Proxy (Direct mode) |
| `13-settings-permissions.png` | Settings · Permissions |
| `14-error-state.png` | Error state — "Load failed: could not reach …" inline callout |
| `15-toast.png` | Toast — "Loaded session" pill (surf + line2 + radius 10) |
| `16-empty-state.png` | Empty state — "No providers yet" (icon tile, title, hint, action) |
| `17-provider-more-menu.png` | Provider "more" popover (Edit/Test/Delete, destructive in red) |
| `18-window-min-860x520.png` | Minimum window — panes flex, chip ellipsizes |
| `19-window-large-1300x850.png` | Large window — layout flexes cleanly |

## 4. Behaviour spot-checks

Performed on the release build with `xdotool` (no regression observed):

- **Chat:** clicking a chat row loads it and raises the "Loaded session" toast
  (`15-toast.png`).
- **Terminal:** typed `echo link-code-ok` at the prompt; output printed and the
  prompt returned (`a18_terminal` during capture).
- **Settings:** all 7 pages opened and rendered bound values; Direct-mode
  dimming confirmed.
- **Providers:** list, add form (live fetch), more-menu, and the error path all
  reached.
- **Command palette / quick-open:** search filters live; "No matches" empty
  state renders.
- **Window:** resized to 860×520 and 1300×850; no overlap or clipping.

## 5. Final report

### Files changed (release 1.0.30 → HEAD, 68 files, +3634 / −1902)

- **`link-ui/resources/style.css`** — the single stylesheet: token block,
  libadwaita named-colour mapping, and every component (`lc-*`) class.
- **`link-ui/resources/fonts/`** — bundled Inter Tight (400/500/600) replacing
  the old Inter/Syncopate files.
- **`link-ui/resources/icons/lc-*-symbolic.svg`** — the bundled 1.7px-stroke
  symbolic icon set (~40 files).
- **`link-ui/src/style.rs`** — font/icon/stylesheet install, dark-scheme force,
  icon-search-path fix.
- **`link-ui/src/window.rs`** — window shell: 40px header, rail, three panes,
  dock, status bar, pane-persistence guard.
- **`link-ui/src/dialogs/chrome.rs`** (new) — the one shared dialog component
  (`Dialog`, `confirm`, and the shared form controls) used by every modal.
- **`link-ui/src/dialogs/settings.rs`**, **`models.rs`**,
  **`command_palette.rs`**, **`approval.rs`** — every modal migrated to chrome.
- **`link-ui/src/panels/{sidebar,editor,agent,bottom,git}.rs`** and
  **`widgets/{chat_message,model_badge}.rs`** — the shell surfaces restyled.
- **`link-ui/src/markdown.rs`**, **`state.rs`** — see §5.1.
- **`docs/ui-audit.md`** (phase 0) and this file.

### 5.1 Logic touched (minimal, presentation-only)

Everything below is a handle/exposure change; no business rule, config format,
keyring call, provider rule, agent behaviour, file format or keybinding changed.

1. **`state.rs`** — one added field: `Widgets.status_dot: gtk::Box`, so the
   agent header can show the model-configured dot. +2 lines, no logic.
2. **`window.rs`** — a `restoring: Rc<Cell<bool>>` guard so GTK's first
   allocation does not clobber the stored/default pane sizes through the
   existing `position` handlers. Purely about persisting layout defaults.
3. **`chrome.rs`** — `Dialog::with_parent(Option<&gtk::Window>, title)` was
   added because the approval/question prompts only hold a parent window, not a
   `UiState`; `Dialog::new` now delegates to it. No behaviour change.
4. **`dialogs/mod.rs`** — registers the new `chrome` module.
5. **`style.rs`** — the icon installer writes the SVGs to
   `<data_dir>/icons/hicolor/scalable/actions/` and adds `<data_dir>/icons` to
   the search path (`gtk::IconTheme` only classifies a directory as symbolic if
   it is named under `scalable/…`). Presentation-only.

### 5.2 Things that could not be matched exactly

1. **The mock is absent.** The brief's source of truth,
   `docs/design/link-code-screens-v2.html`, does not exist anywhere. Every
   value was therefore matched to the written spec's token table, type scale
   and geometry. If the mock is supplied, a pixel diff against it can be added.
2. **No scrim / blur on modals.** Unlike the mock's HTML backdrop, a
   `gtk::Window` modal cannot draw a dimmed/blurred scrim behind itself, and
   `adw::Dialog` is not available in this toolkit version
   (gtk4-rs 0.11 / libadwaita-rs 0.9). Modals are plain `gtk::Window` +
   `gtk::HeaderBar` (42px), so the surface, border and radius match the spec but
   there is no backdrop effect.
3. **No window manager under Xvfb.** Dialogs and popovers are not
   auto-centred/repositioned by a WM; in the screenshots they open at the
   top-left and a popover near the bottom edge can overflow. This is an
   environment artefact, not a layout bug — with a real WM they centre.
4. **A few literal token values in Rust.** Pango markup, the Cairo-drawn editor
   gutter and the bundled SVG files cannot consume GTK named colours, so
   `markdown.rs`, `panels/bottom.rs`, `panels/editor.rs` and `style.rs`'s SVGs
   carry the token values directly (e.g. `#ffb184` on `#292522`). The stylesheet
   itself has **no** hardcoded hex outside the token block.
5. **Terminal and Editor are re-implementations**, not VTE / GtkSourceView
   (documented in `docs/ui-audit.md`). The palette was applied through the
   existing `vt100`+`TextView` renderer and Pango tags; the spec's
   GtkSourceView `.xml` style scheme does not apply.
6. **Approval/question prompts were not screenshotted.** They only appear
   during a live agent tool call, which requires a working provider endpoint and
   a full agent turn. The code was migrated to the shared chrome and reviewed
   (soft `lc-approval-card`, footer destructive Deny / secondary / primary), but
   no runtime capture was possible in this environment.
7. **`cargo fmt` not run** — see §1.

### 5.3 Toolkit assumptions

GTK4 (`gtk4` 0.11, feature `v4_10`) + libadwaita (`libadwaita` 0.9, feature
`v1_4`), against system GTK 4.14.5 / libadwaita 1.5.0. Dark scheme is forced via
`adw::StyleManager::set_color_scheme(ForceDark)` rather than pinning the GTK
theme to `Adwaita-dark` (which imposed a 42px header floor). No new dependencies
were added.
