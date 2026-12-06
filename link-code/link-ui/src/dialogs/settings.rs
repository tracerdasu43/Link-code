//! The Preferences window.
//!
//! Every control applies immediately: it mutates [`UiState::config`] and writes
//! `config.json`, so there is no "OK / Cancel" state to lose. The window is a
//! single-scroll, card-group layout under a horizontal section tab strip, built
//! from the shared [`crate::dialogs::chrome`] frame and controls.

use std::rc::Rc;

use adw::prelude::*;

use link_core::permission::{PermissionMode, PermissionRules};
use link_core::ProxyProtocol;

use crate::dialogs::chrome;
use crate::state::UiState;

const TABS: &[(&str, &str)] = &[
    ("General", "lc-preferences-system-symbolic"),
    ("Appearance", "lc-applications-graphics-symbolic"),
    ("Agent", "lc-sparkle-symbolic"),
    ("Editor", "lc-accessories-text-editor-symbolic"),
    ("Terminal", "lc-utilities-terminal-symbolic"),
    ("Proxy", "lc-network-workgroup-symbolic"),
    ("Permissions", "lc-security-high-symbolic"),
];

pub fn present(state: &Rc<UiState>) {
    let dialog = chrome::Dialog::new(state, "Settings");
    dialog.window.set_default_size(540, 456);

    // ---- build the seven pages -----------------------------------------
    let mut pages: Vec<Page> = Vec::new();
    build_general(state, &mut pages);
    build_appearance(state, &mut pages);
    build_agent(state, &mut pages);
    build_editor(state, &mut pages);
    build_terminal(state, &mut pages);
    build_proxy(state, &mut pages);
    build_permissions(state, &mut pages);

    // ---- stack + section tab strip -------------------------------------
    let stack = gtk::Stack::new();
    stack.add_css_class("lc-settings-stack");
    stack.set_vexpand(true);

    // The seven tabs are content-sized rather than equal-width: at 540px an
    // equal-width strip would have to truncate the longer labels ("Appearance",
    // "Permissions"). Content sizing keeps every label readable and the whole
    // strip inside the dialog's width.
    let nav = gtk::Box::new(gtk::Orientation::Horizontal, 2);
    nav.add_css_class("lc-dialog-nav");

    let mut first: Option<gtk::ToggleButton> = None;
    for (index, (title, icon)) in TABS.iter().enumerate() {
        let tab = gtk::ToggleButton::new();
        tab.add_css_class("lc-dialog-tab");
        match &first {
            Some(first) => tab.set_group(Some(first)),
            None => first = Some(tab.clone()),
        }
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        let image = gtk::Image::from_icon_name(icon);
        image.set_pixel_size(13);
        row.append(&image);
        let label = gtk::Label::new(Some(title));
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        row.append(&label);
        tab.set_child(Some(&row));
        tab.set_active(index == 0);
        let stack = stack.clone();
        let name = pages[index].name.to_string();
        tab.connect_toggled(move |tab| {
            if tab.is_active() {
                stack.set_visible_child_name(&name);
            }
        });
        nav.append(&tab);
    }

    // Each page becomes one stack child.
    for page in &pages {
        stack.add_named(&page.scroll, Some(page.name));
    }

    dialog.add_below_header(&nav);

    // ---- search --------------------------------------------------------
    let search = gtk::SearchEntry::new();
    search.add_css_class("lc-settings-search");
    search.set_placeholder_text(Some("Search settings"));
    search.set_visible(false);
    search.set_hexpand(true);
    {
        let pages = pages.clone();
        let stack = stack.clone();
        search.connect_search_changed(move |entry| {
            let query = entry.text().to_string().to_lowercase();
            filter(&pages, &stack, &query);
        });
    }
    let search_row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    search_row.add_css_class("lc-settings-searchrow");
    search_row.append(&search);
    search_row.set_visible(false);
    dialog.add_below_header(&search_row);

    let search_button = chrome::header_button("lc-system-search-symbolic", "Search settings");
    {
        let search = search.clone();
        let search_row = search_row.clone();
        search_button.connect_clicked(move |_| {
            let show = !search_row.is_visible();
            search_row.set_visible(show);
            if show {
                search.grab_focus();
            } else {
                search.set_text("");
            }
        });
    }
    dialog.add_start(&search_button);

    dialog.root.append(&stack);
    dialog.present();
}

fn save(state: &Rc<UiState>) {
    if let Err(error) = state.save_config() {
        tracing::warn!(%error, "could not save the configuration");
    }
}

// ---------------------------------------------------------------------------
// Page bookkeeping (also powers the search filter)
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct Page {
    name: &'static str,
    scroll: gtk::ScrolledWindow,
    content: gtk::Box,
    /// (group container, card box) pairs, for hiding empty groups.
    groups: Vec<(gtk::Box, gtk::Box)>,
    /// (row widget, lowercase search text) pairs.
    rows: Vec<(gtk::Widget, String)>,
}

impl Page {
    fn new(name: &'static str) -> Self {
        let content = chrome::body_box();
        let scroll = chrome::wrap_scroll(&content);
        Self {
            name,
            scroll,
            content,
            groups: Vec::new(),
            rows: Vec::new(),
        }
    }

    /// Add a card group and return its card box.
    fn group(&mut self, title: &str) -> gtk::Box {
        let (container, card) = chrome::group(title);
        self.content.append(&container);
        self.groups.push((container.clone(), card.clone()));
        card
    }

    /// Add a titled row to a card and register it for search.
    fn row(
        &mut self,
        card: &gtk::Box,
        title: &str,
        subtitle: &str,
        control: &impl IsA<gtk::Widget>,
    ) {
        let widget = chrome::row(title, subtitle, control);
        chrome::card_add(card, widget.upcast_ref());
        self.rows
            .push((widget.upcast(), format!("{title} {subtitle}").to_lowercase()));
    }

    /// Register a custom row/widget for search only.
    fn track(&mut self, widget: &impl IsA<gtk::Widget>, text: &str) {
        self.rows.push((widget.clone().upcast(), text.to_lowercase()));
    }
}

/// Hide rows that do not match, and any group left without a visible row.
fn filter(pages: &[Page], stack: &gtk::Stack, query: &str) {
    let mut first_page: Option<&'static str> = None;
    for page in pages {
        let mut any = false;
        for (row, text) in &page.rows {
            let matches = query.is_empty() || text.contains(query);
            row.set_visible(matches);
            any |= matches;
        }
        for (container, card) in &page.groups {
            let has_visible = card
                .first_child()
                .map(|mut child| {
                    loop {
                        if child.is_visible() {
                            return true;
                        }
                        match child.next_sibling() {
                            Some(next) => child = next,
                            None => return false,
                        }
                    }
                })
                .unwrap_or(false);
            container.set_visible(query.is_empty() || has_visible);
        }
        if any && first_page.is_none() {
            first_page = Some(page.name);
        }
    }
    if !query.is_empty() {
        if let Some(name) = first_page {
            stack.set_visible_child_name(name);
        }
    }
}

// ---------------------------------------------------------------------------
// General
// ---------------------------------------------------------------------------

fn build_general(state: &Rc<UiState>, pages: &mut Vec<Page>) {
    let mut page = Page::new("General");

    let card = page.group("WORKSPACE");
    {
        let state = state.clone();
        let active = state.config.borrow().general.reopen_last_workspace;
        let control = chrome::switch_control(active, move |value| {
            state.config.borrow_mut().general.reopen_last_workspace = value;
            save(&state);
        });
        page.row(
            &card,
            "Reopen the last workspace",
            "When no folder is passed on the command line",
            &control,
        );
    }
    {
        let state = state.clone();
        let value = state.config.borrow().general.recent_limit as f64;
        let control = chrome::stepper(value, 1.0, 50.0, 1.0, 0, move |value| {
            state.config.borrow_mut().general.recent_limit = value as usize;
            save(&state);
        });
        page.row(
            &card,
            "Recent workspaces",
            "How many folders to remember",
            &control,
        );
    }
    {
        let control = language_control(state);
        page.row(&card, "Interface language", "Two-letter code", &control);
    }

    let clone = page.group("WELCOME SCREEN");
    {
        let state = state.clone();
        let active = state.config.borrow().general.show_clone_action;
        let control = chrome::switch_control(active, move |value| {
            state.config.borrow_mut().general.show_clone_action = value;
            save(&state);
        });
        page.row(
            &clone,
            "Show \u{201c}Clone repository\u{201d}",
            "Adds a clone action to the welcome screen",
            &control,
        );
    }

    pages.push(page);
}

/// Mono language value plus a 24px pencil that opens an inline editor.
fn language_control(state: &Rc<UiState>) -> gtk::Box {
    let container = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    container.set_valign(gtk::Align::Center);

    let value = gtk::Label::new(Some(&state.config.borrow().general.language));
    value.add_css_class("lc-mono");
    value.add_css_class("lc-row-value");
    container.append(&value);

    let pencil = gtk::Button::from_icon_name("lc-document-edit-symbolic");
    pencil.add_css_class("lc-icon-btn");
    pencil.add_css_class("lc-icon-24");
    pencil.set_tooltip_text(Some("Edit language"));
    container.append(&pencil);

    let popover = gtk::Popover::new();
    popover.add_css_class("lc-popover");
    popover.set_parent(&pencil);
    let body = gtk::Box::new(gtk::Orientation::Vertical, 6);
    body.set_margin_top(6);
    body.set_margin_bottom(6);
    body.set_margin_start(8);
    body.set_margin_end(8);
    let entry = chrome::text_field(
        &state.config.borrow().general.language,
        "en",
        true,
        {
            let state = state.clone();
            let value = value.clone();
            move |text| {
                value.set_text(&text);
                state.config.borrow_mut().general.language = text;
                save(&state);
            }
        },
    );
    entry.set_width_chars(10);
    body.append(&entry);
    popover.set_child(Some(&body));
    {
        let popover = popover.clone();
        pencil.connect_clicked(move |_| popover.popup());
    }

    container
}

// ---------------------------------------------------------------------------
// Appearance
// ---------------------------------------------------------------------------

fn build_appearance(state: &Rc<UiState>, pages: &mut Vec<Page>) {
    let mut page = Page::new("Appearance");

    let text = page.group("EDITOR TEXT");
    {
        let state = state.clone();
        let value = state.config.borrow().appearance.editor_font.clone();
        let control = chrome::text_field(&value, "Inter Tight", false, move |value| {
            state.config.borrow_mut().appearance.editor_font = value;
            save(&state);
        });
        page.row(&text, "Editor font", "The typeface used in the editor", &control);
    }
    {
        let state = state.clone();
        let value = state.config.borrow().appearance.editor_font_size;
        let control = chrome::stepper(value, 8.0, 32.0, 0.5, 1, move |value| {
            state.config.borrow_mut().appearance.editor_font_size = value;
            save(&state);
        });
        page.row(&text, "Editor font size", "In points", &control);
    }

    let window = page.group("WINDOW");
    {
        let state = state.clone();
        let value = state.config.borrow().appearance.ui_scale;
        let control = chrome::stepper(value, 0.8, 1.6, 0.05, 2, move |value| {
            state.config.borrow_mut().appearance.ui_scale = value;
            save(&state);
        });
        page.row(&window, "Interface scale", "0.80 \u{2013} 1.60", &control);
    }
    {
        let state = state.clone();
        let active = state.config.borrow().appearance.high_contrast;
        let control = chrome::switch_control(active, move |value| {
            state.config.borrow_mut().appearance.high_contrast = value;
            save(&state);
        });
        page.row(
            &window,
            "High contrast",
            "Stronger borders and brighter dim text",
            &control,
        );
    }
    {
        let state = state.clone();
        let active = state.config.borrow().appearance.respect_reduced_motion;
        let control = chrome::switch_control(active, move |value| {
            state.config.borrow_mut().appearance.respect_reduced_motion = value;
            save(&state);
        });
        page.row(
            &window,
            "Respect reduced motion",
            "Disable non-essential animations",
            &control,
        );
    }

    pages.push(page);
}

// ---------------------------------------------------------------------------
// Agent
// ---------------------------------------------------------------------------

fn build_agent(state: &Rc<UiState>, pages: &mut Vec<Page>) {
    let mut page = Page::new("Agent");

    let behaviour = page.group("BEHAVIOUR");
    {
        let state = state.clone();
        let labels: Vec<&str> = PermissionMode::ALL.iter().map(|mode| mode.label()).collect();
        let selected = PermissionMode::ALL
            .iter()
            .position(|mode| *mode == state.config.borrow().agent.default_mode)
            .unwrap_or(0) as u32;
        let control = chrome::dropdown(&labels, selected, move |index| {
            if let Some(mode) = PermissionMode::ALL.get(index) {
                state.set_mode(*mode);
                save(&state);
            }
        });
        page.row(
            &behaviour,
            "Default permission mode",
            "Also adjustable from the composer chip",
            &control,
        );
    }
    {
        let state = state.clone();
        let value = state.config.borrow().agent.max_tool_iterations as f64;
        let control = chrome::stepper(value, 1.0, 200.0, 1.0, 0, move |value| {
            state.config.borrow_mut().agent.max_tool_iterations = value as u32;
            save(&state);
        });
        page.row(&behaviour, "Maximum tool iterations", "Stops a runaway loop", &control);
    }
    {
        let state = state.clone();
        let value = state.config.borrow().agent.max_output_tokens as f64;
        let control = chrome::stepper(value, 256.0, 131_072.0, 256.0, 0, move |value| {
            state.config.borrow_mut().agent.max_output_tokens = value as u32;
            save(&state);
        });
        page.row(&behaviour, "Maximum output tokens", "Per model response", &control);
    }
    {
        let state = state.clone();
        let value = state.config.borrow().agent.shell_timeout_secs as f64;
        let control = chrome::stepper(value, 5.0, 3_600.0, 5.0, 0, move |value| {
            state.config.borrow_mut().agent.shell_timeout_secs = value as u64;
            save(&state);
        });
        page.row(
            &behaviour,
            "Shell timeout",
            "Seconds before a command is killed",
            &control,
        );
    }
    {
        let state = state.clone();
        let value = state.config.borrow().agent.auto_compact_threshold;
        let control = chrome::stepper(value, 0.1, 0.98, 0.01, 2, move |value| {
            state.config.borrow_mut().agent.auto_compact_threshold = value;
            save(&state);
        });
        page.row(
            &behaviour,
            "Auto-compact threshold",
            "Share of the context window before compaction",
            &control,
        );
    }

    let safety = page.group("SAFETY AND EXTRAS");
    let switches: [(&str, &str, fn(&link_core::config::AgentSettings) -> bool, fn(&mut link_core::config::AgentSettings, bool)); 4] = [
        (
            "Protect secrets",
            "Redact secret-looking values before they reach a model",
            |agent| agent.protect_secrets,
            |agent, value| agent.protect_secrets = value,
        ),
        (
            "Next-step suggestions",
            "Ask the model for follow-up chips after each answer",
            |agent| agent.generate_suggestions,
            |agent, value| agent.generate_suggestions = value,
        ),
        (
            "Web tools",
            "Adds web_fetch (sends requests off the machine)",
            |agent| agent.enable_web_tools,
            |agent, value| agent.enable_web_tools = value,
        ),
        (
            "Inline completion",
            "Ghost text in the editor (uses the completion role)",
            |agent| agent.inline_completion,
            |agent, value| agent.inline_completion = value,
        ),
    ];
    for (title, subtitle, get, set) in switches {
        let state = state.clone();
        let active = get(&state.config.borrow().agent);
        let control = chrome::switch_control(active, move |value| {
            set(&mut state.config.borrow_mut().agent, value);
            save(&state);
        });
        page.row(&safety, title, subtitle, &control);
    }

    pages.push(page);
}

// ---------------------------------------------------------------------------
// Editor
// ---------------------------------------------------------------------------

fn build_editor(state: &Rc<UiState>, pages: &mut Vec<Page>) {
    let mut page = Page::new("Editor");

    let text = page.group("TEXT");
    {
        let state = state.clone();
        let value = state.config.borrow().editor.tab_width as f64;
        let control = chrome::stepper(value, 1.0, 16.0, 1.0, 0, move |value| {
            state.config.borrow_mut().editor.tab_width = value as u32;
            save(&state);
        });
        page.row(&text, "Tab width", "Spaces per indentation level", &control);
    }
    add_editor_switch(
        &mut page,
        state,
        &text,
        "Insert spaces",
        "Use spaces instead of tab characters",
        |editor| editor.insert_spaces,
        |editor, value| editor.insert_spaces = value,
    );
    add_editor_switch(
        &mut page,
        state,
        &text,
        "Word wrap",
        "Wrap long lines instead of scrolling",
        |editor| editor.word_wrap,
        |editor, value| editor.word_wrap = value,
    );
    add_editor_switch(
        &mut page,
        state,
        &text,
        "Trim trailing whitespace",
        "Strip spaces at the end of lines when saving",
        |editor| editor.trim_trailing_whitespace,
        |editor, value| editor.trim_trailing_whitespace = value,
    );

    let behaviour = page.group("BEHAVIOUR");
    add_editor_switch(
        &mut page,
        state,
        &behaviour,
        "Auto-indent",
        "Match the previous line's indentation",
        |editor| editor.auto_indent,
        |editor, value| editor.auto_indent = value,
    );
    add_editor_switch(
        &mut page,
        state,
        &behaviour,
        "Format on save",
        "Run the configured formatter before writing",
        |editor| editor.format_on_save,
        |editor, value| editor.format_on_save = value,
    );

    pages.push(page);
}

fn add_editor_switch(
    page: &mut Page,
    state: &Rc<UiState>,
    card: &gtk::Box,
    title: &str,
    subtitle: &str,
    get: fn(&link_core::config::EditorSettings) -> bool,
    set: fn(&mut link_core::config::EditorSettings, bool),
) {
    let state = state.clone();
    let active = get(&state.config.borrow().editor);
    let control = chrome::switch_control(active, move |value| {
        set(&mut state.config.borrow_mut().editor, value);
        save(&state);
    });
    page.row(card, title, subtitle, &control);
}

// ---------------------------------------------------------------------------
// Terminal
// ---------------------------------------------------------------------------

fn build_terminal(state: &Rc<UiState>, pages: &mut Vec<Page>) {
    let mut page = Page::new("Terminal");
    let group = page.group("SHELL");

    {
        let state = state.clone();
        let value = state.config.borrow().terminal.shell.clone();
        let control = chrome::text_field(&value, "/bin/bash", true, move |value| {
            state.config.borrow_mut().terminal.shell = value;
            save(&state);
        });
        page.row(&group, "Shell", "Command used for embedded terminals", &control);
    }
    {
        let state = state.clone();
        let value = state.config.borrow().terminal.font_size;
        let control = chrome::stepper(value, 8.0, 32.0, 0.5, 1, move |value| {
            state.config.borrow_mut().terminal.font_size = value;
            save(&state);
        });
        page.row(&group, "Font size", "Points", &control);
    }
    {
        let state = state.clone();
        let value = state.config.borrow().terminal.scrollback_lines as f64;
        let control = chrome::stepper(value, 100.0, 200_000.0, 100.0, 0, move |value| {
            state.config.borrow_mut().terminal.scrollback_lines = value as u32;
            save(&state);
        });
        page.row(&group, "Scrollback", "Lines kept in memory", &control);
    }
    {
        let state = state.clone();
        let active = state.config.borrow().terminal.cursor_blink;
        let control = chrome::switch_control(active, move |value| {
            state.config.borrow_mut().terminal.cursor_blink = value;
            save(&state);
        });
        page.row(
            &group,
            "Blinking cursor",
            "Show a blinking caret in embedded terminals",
            &control,
        );
    }

    pages.push(page);
}

// ---------------------------------------------------------------------------
// Proxy
// ---------------------------------------------------------------------------

fn build_proxy(state: &Rc<UiState>, pages: &mut Vec<Page>) {
    let mut page = Page::new("Proxy");
    // The Proxy page carries a heading, a lede, two cards and a note, so it
    // packs its rows more tightly than the other pages to fit without scrolling.
    page.content.set_spacing(5);

    page.content.append(&chrome::heading("Proxy server"));
    page.content.append(&chrome::lede(
        "Every outbound request \u{2014} model calls, endpoint discovery and web tools \u{2014} \
         goes through this proxy. Choose Direct to turn it off.",
    ));

    // The dimmable area holds the host/port pair and the auth card; the
    // protocol control stays live so Direct can be undone.
    let dim = gtk::Box::new(gtk::Orientation::Vertical, 16);
    page.content.append(&dim);

    let current = state.config.borrow().proxy.clone();
    let selected = ProxyProtocol::ALL
        .iter()
        .position(|protocol| *protocol == current.protocol)
        .unwrap_or(0);
    let direct = current.protocol == ProxyProtocol::None;

    // Host + port pair.
    let host_port = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    host_port.add_css_class("lc-field-pair");
    {
        let host = gtk::Box::new(gtk::Orientation::Vertical, 4);
        host.set_hexpand(true);
        host.append(&chrome::mini_label("Host"));
        let host_field = {
            let state = state.clone();
            chrome::text_field(
                &current.host,
                "proxy.example.com",
                true,
                move |value| {
                    state.config.borrow_mut().proxy.host = value;
                    save(&state);
                },
            )
        };
        host.append(&host_field);

        let port = gtk::Box::new(gtk::Orientation::Vertical, 4);
        port.append(&chrome::mini_label("Port"));
        let port_field = {
            let state = state.clone();
            chrome::stepper(
                current.port as f64,
                1.0,
                65_535.0,
                1.0,
                0,
                move |value| {
                    state.config.borrow_mut().proxy.port = value.round() as u16;
                    save(&state);
                },
            )
        };
        port.append(&port_field);

        host_port.append(&host);
        host_port.append(&port);
    }

    // Auth card.
    let (auth_container, auth_card) = chrome::group("AUTHENTICATION (OPTIONAL)");
    dim.append(&auth_container);
    page.groups.push((auth_container.clone(), auth_card.clone()));
    {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        row.add_css_class("lc-row");
        row.add_css_class("lc-auth-row");

        let user = gtk::Box::new(gtk::Orientation::Vertical, 4);
        user.set_hexpand(true);
        user.append(&chrome::mini_label("Username"));
        let user_field = {
            let state = state.clone();
            chrome::text_field(&current.username, "Not set", true, move |value| {
                state.config.borrow_mut().proxy.username = value;
                save(&state);
            })
        };
        user.append(&user_field);

        let pass = gtk::Box::new(gtk::Orientation::Vertical, 4);
        pass.set_hexpand(true);
        pass.append(&chrome::mini_label("Password"));
        let pass_field = {
            let state = state.clone();
            chrome::password_field(&current.password, move |value| {
                state.config.borrow_mut().proxy.password = value;
                save(&state);
            })
        };
        pass.append(&pass_field);

        row.append(&user);
        row.append(&pass);
        chrome::card_add(&auth_card, row.upcast_ref());
        page.track(&auth_card, "authentication username password");
    }

    // Protocol segmented control (created after host/port so it can dim them).
    let server_card = page.group("");
    {
        let control = chrome::segmented(
            &["Direct", "HTTP", "HTTPS", "SOCKS4", "SOCKS5"],
            selected,
            {
                let state = state.clone();
                let host_port = host_port.clone();
                let auth_container = auth_container.clone();
                move |index| {
                    if let Some(protocol) = ProxyProtocol::ALL.get(index) {
                        state.config.borrow_mut().proxy.protocol = *protocol;
                        save(&state);
                        let direct = *protocol == ProxyProtocol::None;
                        for target in [host_port.clone(), auth_container.clone()] {
                            target.set_sensitive(!direct);
                            target.set_opacity(if direct { 0.38 } else { 1.0 });
                        }
                    }
                }
            },
        );
        page.row(&server_card, "Protocol", "How outbound traffic is tunnelled", &control);
        chrome::card_add(&server_card, host_port.upcast_ref());
    }

    apply_dim(&host_port, &auth_container, direct);
    page.content.append(&chrome::note(
        "lc-security-high-symbolic",
        "The password is kept in the system keyring (or the local secret file), never in config.json.",
    ));

    pages.push(page);
}

fn apply_dim(host_port: &gtk::Box, auth: &gtk::Box, direct: bool) {
    for target in [host_port.clone(), auth.clone()] {
        target.set_sensitive(!direct);
        target.set_opacity(if direct { 0.38 } else { 1.0 });
    }
}

// ---------------------------------------------------------------------------
// Permissions
// ---------------------------------------------------------------------------

fn build_permissions(state: &Rc<UiState>, pages: &mut Vec<Page>) {
    let mut page = Page::new("Permissions");

    let allow = page.group("ALWAYS ALLOW");
    {
        let state = state.clone();
        let rules = state.config.borrow().permissions.clone();
        let text = rules.allow_always.iter().cloned().collect::<Vec<_>>().join(", ");
        let control = chrome::text_field(&text, "bash:cargo test*", true, move |text| {
            let rules = PermissionRules {
                allow_always: split_patterns(&text),
                deny_always: state.config.borrow().permissions.deny_always.clone(),
            };
            state.config.borrow_mut().permissions = rules;
            save(&state);
        });
        control.set_hexpand(true);
        page.row(&allow, "Allow patterns", "Comma separated", &control);
    }

    let deny = page.group("ALWAYS DENY");
    {
        let state = state.clone();
        let rules = state.config.borrow().permissions.clone();
        let text = rules.deny_always.iter().cloned().collect::<Vec<_>>().join(", ");
        let control = chrome::text_field(&text, "bash:rm -rf*", true, move |text| {
            let rules = PermissionRules {
                allow_always: state.config.borrow().permissions.allow_always.clone(),
                deny_always: split_patterns(&text),
            };
            state.config.borrow_mut().permissions = rules;
            save(&state);
        });
        control.set_hexpand(true);
        page.row(&deny, "Deny patterns", "Refused even in Full auto", &control);
    }

    pages.push(page);
}

fn split_patterns(text: &str) -> std::collections::BTreeSet<String> {
    text.split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect()
}
