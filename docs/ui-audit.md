# Link Code — UI audit (restyle phase 0)

Date: 2026-12-06
Scope: `link-code/link-ui` (the only crate that owns presentation)
Baseline: release 1.0.30, working tree clean, single commit per phase planned.

> **Blocker:** the design reference named in the brief,
> `docs/design/link-code-screens-v2.html`, **does not exist** anywhere in the
> repository or on this machine (`find / -iname '*link-code-screens*'`
> returns nothing; there is no `docs/` directory and no `.html` file in git
> history). All colour/typography/spacing values in this audit therefore come
> from the written spec in the task, not from the mock. The mock must be
> supplied before “exact match to the mock” can be verified.

> **Environment:** this sandbox has **no display** (`DISPLAY` and
> `WAYLAND_DISPLAY` are empty) and **no browser** (`which firefox` returns
> nothing). Running the GTK app or opening the mock side-by-side is not
> possible here. Screenshots required by section 10 must be taken in an
> environment with a display (or via Xvfb, which is not currently installed).

---

## 1. Toolkit

**GTK4 + libadwaita (gtk4-rs / libadwaita-rs).** Confirmed in
`link-code/link-ui/Cargo.toml`:

| Crate | Version | Notes |
|---|---|---|
| `gtk4` | 0.11.5 (`v4_10`) | primary toolkit |
| `libadwaita` | 0.9.2 (`v1_4`) | `ApplicationWindow`, `ToolbarView`, `PreferencesWindow`, `ToastOverlay` |

Not iced/egui/Slint. Styling is a single `gtk::CssProvider` loaded at
`STYLE_PROVIDER_PRIORITY_APPLICATION`, so the token block becomes `@define-color`
named colours per the brief.

Two third-party surfaces differ from the brief's assumptions:

- **Terminal is NOT VTE.** It is a real PTY via `portable-pty 0.9` parsed by
  `vt100 0.15` and rendered into a `gtk::TextView` with custom Pango tags.
  There is no VTE palette/font/cursor API; colour, font and the blinking
  block cursor must be implemented against the existing `vt100` renderer
  (`panels/bottom.rs`, `TerminalView`).
- **Editor is NOT GtkSourceView.** It is a plain `gtk::TextView` plus a
  `gtk::DrawingArea` gutter. There is no `.xml` style scheme and adding
  `sourceview5` is out of scope for a UI-only pass, so the palette is applied
  through Pango text tags / CSS on the existing widgets.

## 2. File → surface map

All paths relative to `link-code/link-ui/`.

### Shell / chrome

| Surface | File | Build entry |
|---|---|---|
| Window, header bar, rail, panes, status bar | `src/window.rs` | `LinkWindow::build` |
| App bootstrap, global actions, accelerators | `src/app.rs` | `run`, `install_accels` |
| Fonts, icon theme, stylesheet install, dark scheme | `src/style.rs` | `install`, `apply_preferences` |
| Shared state + widget handles | `src/state.rs` | `UiState`, `Widgets` |
| Status bar (26px) | `src/widgets/status_bar.rs` | `build`, `refresh` |

### Panels

| Surface | File | Build entry |
|---|---|---|
| Sidebar (workspace card, threads, file tree, bottom dock) | `src/panels/sidebar.rs` | `build`, `refresh_files`, `refresh_history`, `render_history`, `thread_card`, `add_dir_row`, `add_file_row`, `attach_context_menu`, `confirm_delete`, `prompt_rename` |
| Editor (tab strip, welcome page, gutter, diff bar, AI review) | `src/panels/editor.rs` | `build`, `welcome_page`, `build_diff_bar`, `build_code_area`, `draw_gutter`, `show_diff_review`, `open_code_preview` |
| Agent panel (messages, activity, tasks, composer) | `src/panels/agent.rs` | `build`, `TaskPanel`, `send_message`, `handle_event`, `render_suggestions`, `refresh_composer` |
| Bottom dock (terminal / output / problems) | `src/panels/bottom.rs` | `build`, `TerminalView`, `TerminalState`, `tab_label` |
| Git dialog (account, clone, commit, changes) | `src/panels/git.rs` | `build`, `present`, `render_repos`, `change_row` |

### Dialogs

| Surface | File | Build entry |
|---|---|---|
| Settings (7 pages) | `src/dialogs/settings.rs` | `present`, `general_page`, `appearance_page`, `agent_page`, `editor_page`, `terminal_page`, `proxy_page`, `permissions_page` |
| AI Providers list + add/edit form | `src/dialogs/models.rs` | `present`, `provider_card`, `present_form`, `Form`, `pick_model`, `provider_docs` |
| Command palette / quick open | `src/dialogs/command_palette.rs` | `present`, `present_quick_open`, `build_palette` |
| Permission approval + ask dialogs | `src/dialogs/approval.rs` | `GtkApprover::approve`, `show_modal`, `GtkAsker`, `show_question` |

### Chat widgets

| Surface | File | Build entry |
|---|---|---|
| Assistant/user bubbles, notice, error card, plan card, markdown | `src/widgets/chat_message.rs` | `BlockView`, `user_bubble`, `notice`, `error_card`, `plan_card`, `render_markdown_into` |
| Tool-call cards | `src/widgets/tool_chip.rs` | `ToolChip::new`, `refresh`, `set_summary` |
| File-edit cards | `src/widgets/edit_chip.rs` | `EditChip::new`, `refresh` |
| Model picker popover | `src/widgets/model_badge.rs` | `show_picker`, `model_card`, `provider_tab` |
| Ellipsizing label helpers | `src/widgets/mod.rs` | `ellipsizing_label`, `set_button_text` |

### Non-UI (must not change)

`link-core`, `link-models`, `link-tools`, `link-app` — no view code.

## 3. Current design system vs. the brief

The app already has a token-based stylesheet (`resources/style.css`, 1263
lines) with a **warm charcoal + salmon** palette that is *conceptually* the
same family as the brief but **numerically different**. A full palette and
scale swap is required.

| Role | Current (`@lc_*`) | Brief token | Delta |
|---|---|---|---|
| window bg | `#252524` | `#13110f` | much darker, warmer |
| panel | `#2a2928` | `#191614` | darker, warmer |
| surface/card | `#2e2d2b` | `#201d1a` | darker, warmer |
| hover / raise | `#353331` | `#292522` | darker |
| border | `rgba(255,255,255,.06)` | `rgba(255,236,220,.07)` | warm hairline |
| border strong | `rgba(255,255,255,.12)` | `rgba(255,236,220,.13)` | warm |
| text | `#ede8e2` | `#eee8e2` | ~same |
| muted | `#9b948c` | `#9a918a` | ~same |
| faint | `#6f6963` | `#69625c` | slightly darker |
| accent | `#e8927c` | `#f2905f` | more saturated orange |
| accent tint | `rgba(232,146,124,.14)` | `rgba(242,144,95,.13)` | hue shift |
| ok | `#6fbf73` | `#7fcf9a` | brighter green |
| radii | cards 14, composer 24, btns 12, tiles 12 | cards 10, chips/btns 7–9, dialogs 14, window 12 | flatter |
| base font | 11px | 12.5px | larger |
| fonts | Inter, JetBrains Mono, Syncopate | Inter Tight, JetBrains Mono | Inter Tight not bundled |
| window | 960×620 | 1008×620 | wider |
| rail | 48px | 44px | −4px |
| sidebar default | 260px | 216px | −44px |
| agent default | ~⅓ of columns (min 300) | 292px | fixed |
| terminal default | 160px | 168px | +8px |
| header | system `gtk::HeaderBar` + window controls | custom 40px client header | rebuild |
| settings | `adw::PreferencesWindow` 620×560, `PreferencesPage` nav | custom dialog 540×456, horizontal tab strip + card groups | rebuild |

`libadwaita` named colours (`accent_bg_color`, `window_bg_color`, `view_bg_color`,
`headerbar_bg_color`, `card_bg_color`, `popover_bg_color`, `dialog_bg_color`,
`sidebar_bg_color`, …) are **not currently remapped**, so stock adw widgets
(popovers, dialogs, `adw` rows) fall back to Adwaita's own blues/greys. The
brief requires mapping them to the token palette.

## 4. Where styling is currently hardcoded

1. **Inline hex / rgba in CSS** outside the `@define-color` block: file-type
   colours (`.lc-ftype-*`, `.lc-folder*`, ~20 values), diff tints
   (`.diff-added/removed`), `#f0a48f`, `#3b3937`, `#32302e`, provider tile
   colours (`#d9a066`, `#6cb6ff`, `#b0a08e`), copy/chat greys.
2. **Inline Pango markup** with literal colours: `chat_message.rs`
   `render_markdown_prose_only` uses `foreground="#9B948C"`.
3. **Layout constants in Rust**, not CSS: every `set_margin_*`,
   `set_size_request`, `set_width_request`/`set_height_request`,
   `set_pixel_size`, `set_min_content_height`, pane positions in
   `window.rs` (rail 48, sidebar 280, editor 400, editor/agent mins).
4. **Icon names** are stock Adwaita/system names spread across every file
   (`folder-open-symbolic`, `emblem-system-symbolic`, `applications-system-symbolic`,
   `view-list-symbolic`, `utilities-terminal-symbolic`, …) — the brief wants a
   single bundled 1.7px-stroke symbolic set.
5. **Window/dialog chrome** built imperatively (`gtk::HeaderBar::new()` in
   window.rs, models.rs, command_palette.rs, approval.rs; `adw::PreferencesWindow`
   in settings.rs) — no shared dialog component.

## 5. Surfaces to restyle (feature-complete inventory)

Every existing screen, dialog, popover and state must survive the pass.

**Screens / regions:** title bar · icon rail (explorer, history, agent,
terminal, grid) · sidebar (workspace card, threads list, file tree + filter,
bottom dock) · center welcome · editor tab strip · editor body + gutter · diff
review bar · terminal dock (Terminal/Output/Problems) · agent panel (activity
line, jump-to-latest, message log, task bar + popover, context meter, composer,
attachments, suggestion chips) · status bar · git dialog.

**Dialogs / popovers:** Settings ×7 pages · AI Providers list · Add/Edit
provider form (with key pool rows, fetch-models, test connection) · command
palette · quick open · model picker popover · approval modal · ask/question
modal · file-tree context menu · terminal context menu · provider help popover ·
task checklist popover.

**States:** welcome/empty workspace · no providers · no problems · no files ·
scanning · no matches · error cards · approval prompts · inline AI diff review ·
streaming/typing · toasts.

**Chat components:** user bubble · assistant block (streaming + final) ·
thinking expander · tool-call card (pending/running/done/failed/denied) ·
file-edit card (add/remove counts, status) · diff card · error card · plan card ·
code block (shown in editor) · todo/task rows · suggestion chips.

## 6. Functional invariants (must not regress)

Open folder · new session · resume last session · session history (rename,
export, delete) · file tree navigation + context menu + filter · editor open/
save/reload · inline AI diff review (accept/revert) · agent send/stream/stop ·
tool + edit cards · approval decisions (once/session/always + deny feedback) ·
task checklist · model picker + provider management (key pool, failover, test
connection) · proxy config + keyring · Git connect/clone/commit/push ·
command palette / quick open · all accelerators · pane-size persistence in
`config.layout` · terminal PTY/paste/resize.

## 7. Styling-change guidance (to keep the diff safe)

- No `link-core` / `link-models` / `link-tools` / `link-app` changes.
- Only view code, CSS, icons, fonts, widget composition.
- Where the brief needs a widget handle that does not exist (e.g. a proxy
  segmented control or a `Direct` dim state), add a minimal handle and note it.
- Keep `config` field names and persistence identical; the Settings proxy page
  must still write `config.proxy.*` and the keyring exactly as today.
