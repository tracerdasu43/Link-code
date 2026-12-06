//! One reusable modal-dialog chrome plus the shared form controls.
//!
//! Every dialog in the app (Settings, AI Providers, the command palette, the
//! approval prompt) draws its frame from [`Dialog`]: the `surf` surface, a
//! 42px header with a centred title, a single close button, Escape handling and
//! an optional pinned footer. The helpers below build the card-group rows and
//! controls those dialogs share, so the presentation stays identical
//! everywhere.

use std::cell::Cell;
use std::rc::Rc;

use adw::prelude::*;

use crate::state::UiState;

// ---------------------------------------------------------------------------
// Dialog chrome
// ---------------------------------------------------------------------------

pub struct Dialog {
    pub window: gtk::Window,
    pub header: gtk::HeaderBar,
    /// The window's vertical container: header-adjacent widgets, the body and
    /// then the pinned footer.
    pub root: gtk::Box,
    pub footer: gtk::Box,
    footer_added: Cell<bool>,
}

impl Dialog {
    /// Build the shared frame: a modal `gtk::Window` with the `lc-dialog`
    /// surface, a 42px header carrying a centred title and a close button, and
    /// Escape-to-close bound at capture phase.
    pub fn new(state: &Rc<UiState>, title: &str) -> Rc<Self> {
        let parent = state.widgets().map(|widgets| widgets.window.clone());
        Self::with_parent(parent.as_ref().map(|window| window.upcast_ref::<gtk::Window>()), title)
    }

    /// Build the frame without a [`UiState`], for callers (the approval and
    /// question prompts) that only hold the parent window.
    pub fn with_parent(parent: Option<&gtk::Window>, title: &str) -> Rc<Self> {
        let window = gtk::Window::builder()
            .title(title)
            .modal(true)
            .resizable(true)
            .default_width(540)
            .build();
        window.add_css_class("lc-dialog");
        if let Some(parent) = parent {
            window.set_transient_for(Some(parent));
        }

        let header = gtk::HeaderBar::new();
        header.add_css_class("lc-dialog-header");
        header.set_show_title_buttons(false);
        let title_label = gtk::Label::new(Some(title));
        title_label.add_css_class("lc-dialog-title");
        header.set_title_widget(Some(&title_label));

        let close = gtk::Button::from_icon_name("lc-window-close-symbolic");
        close.add_css_class("lc-icon-btn");
        close.add_css_class("flat");
        close.set_tooltip_text(Some("Close"));
        {
            let window = window.clone();
            close.connect_clicked(move |_| window.close());
        }
        header.pack_end(&close);
        window.set_titlebar(Some(&header));

        {
            let dialog = window.clone();
            let key = gtk::EventControllerKey::new();
            key.set_propagation_phase(gtk::PropagationPhase::Capture);
            key.connect_key_pressed(move |_, keyval, _, _| {
                if keyval == gtk::gdk::Key::Escape {
                    dialog.close();
                    gtk::glib::Propagation::Stop
                } else {
                    gtk::glib::Propagation::Proceed
                }
            });
            window.add_controller(key);
        }

        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.add_css_class("lc-dialog-root");
        let footer = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        footer.add_css_class("lc-dialog-footer");
        footer.set_halign(gtk::Align::End);
        window.set_child(Some(&root));

        Rc::new(Self {
            window,
            header,
            root,
            footer,
            footer_added: Cell::new(false),
        })
    }

    /// Add a widget to the header's leading group (packed left).
    pub fn add_start(&self, widget: &impl IsA<gtk::Widget>) {
        self.header.pack_start(widget);
    }

    /// Add a widget to the header's trailing group; it sits to the left of the
    /// close button.
    pub fn add_end(&self, widget: &impl IsA<gtk::Widget>) {
        self.header.pack_end(widget);
    }

    /// Insert a widget directly beneath the header (a nav strip or search bar).
    pub fn add_below_header(&self, widget: &impl IsA<gtk::Widget>) {
        self.root.insert_child_after(widget, None::<&gtk::Widget>);
    }

    /// Append a button to the pinned footer, creating the footer bar on first
    /// use.
    pub fn add_footer(&self, widget: &impl IsA<gtk::Widget>) {
        if !self.footer_added.get() {
            self.root.append(&self.footer);
            self.footer_added.set(true);
        }
        self.footer.append(widget);
    }

    pub fn present(&self) {
        self.window.present();
    }
}

/// A narrow confirmation dialog (~380): the question is the header title, the
/// body is one or two muted lines, and the destructive action is a red-tinted
/// button rather than the orange accent. Confirm closes the dialog and then
/// runs `on_confirm`.
pub fn confirm(
    state: &Rc<UiState>,
    title: &str,
    body: &str,
    confirm_label: &str,
    on_confirm: impl Fn() + 'static,
) -> Rc<Dialog> {
    let dialog = Dialog::new(state, title);
    dialog.window.set_default_size(380, -1);

    if !body.is_empty() {
        let body_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
        body_box.add_css_class("lc-confirm-body");
        let body_label = gtk::Label::new(Some(body));
        body_label.add_css_class("lc-confirm-text");
        body_label.set_xalign(0.0);
        body_label.set_wrap(true);
        body_label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        body_box.append(&body_label);
        dialog.root.append(&body_box);
    }

    let cancel = gtk::Button::with_label("Cancel");
    cancel.add_css_class("lc-secondary");
    {
        let window = dialog.window.clone();
        cancel.connect_clicked(move |_| window.close());
    }

    let confirm = gtk::Button::with_label(confirm_label);
    confirm.add_css_class("lc-destructive");
    {
        let window = dialog.window.clone();
        let on_confirm = Rc::new(on_confirm);
        confirm.connect_clicked(move |_| {
            window.close();
            on_confirm();
        });
    }

    dialog.add_footer(&cancel);
    dialog.add_footer(&confirm);
    dialog
}

/// A 28px header icon button.
pub fn header_button(icon: &str, tooltip: &str) -> gtk::Button {
    let button = gtk::Button::from_icon_name(icon);
    button.add_css_class("lc-icon-btn");
    button.add_css_class("flat");
    button.set_tooltip_text(Some(tooltip));
    button
}

// ---------------------------------------------------------------------------
// Body scaffolding
// ---------------------------------------------------------------------------

/// The padded, scrolling content column shared by dialogs.
pub fn body_box() -> gtk::Box {
    let body = gtk::Box::new(gtk::Orientation::Vertical, 16);
    body.add_css_class("lc-dialog-body");
    body.set_valign(gtk::Align::Start);
    body
}

/// Wrap content in the thin overlay scrollbar used across the app.
pub fn wrap_scroll(content: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .vexpand(true)
        .child(content)
        .build();
    scroll.add_css_class("lc-dialog-scroll");
    scroll
}

// ---------------------------------------------------------------------------
// Card groups and rows
// ---------------------------------------------------------------------------

/// A settings card group: an optional section label above a `panel` card.
/// Returns `(container, card)`; append rows to the card with [`card_add`].
pub fn group(title: &str) -> (gtk::Box, gtk::Box) {
    let container = gtk::Box::new(gtk::Orientation::Vertical, 5);
    container.add_css_class("lc-group");
    if !title.is_empty() {
        let label = gtk::Label::new(Some(title));
        label.add_css_class("lc-group-title");
        label.set_xalign(0.0);
        container.append(&label);
    }
    let card = gtk::Box::new(gtk::Orientation::Vertical, 0);
    card.add_css_class("lc-card");
    container.append(&card);
    (container, card)
}

/// Add a row to a card, drawing a hairline divider above every row but the
/// first. Callers that filter rows can hide a row and its divider together.
pub fn card_add(card: &gtk::Box, child: &gtk::Widget) {
    if card.first_child().is_some() {
        child.add_css_class("lc-row-divided");
    }
    card.append(child);
}

/// A title + subtitle row with its control pinned to the right edge.
pub fn row(title: &str, subtitle: &str, control: &impl IsA<gtk::Widget>) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    row.add_css_class("lc-row");
    let text = gtk::Box::new(gtk::Orientation::Vertical, 2);
    text.set_hexpand(true);
    text.set_valign(gtk::Align::Center);
    let title_label = gtk::Label::new(Some(title));
    title_label.add_css_class("lc-row-title");
    title_label.set_xalign(0.0);
    text.append(&title_label);
    if !subtitle.is_empty() {
        let sub = gtk::Label::new(Some(subtitle));
        sub.add_css_class("lc-row-sub");
        sub.set_xalign(0.0);
        sub.set_wrap(true);
        text.append(&sub);
    }
    row.append(&text);
    row.append(control);
    row
}

/// A section heading inside the body (bigger than a card label).
pub fn heading(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.add_css_class("lc-heading");
    label.set_xalign(0.0);
    label
}

/// A muted paragraph under a heading.
pub fn lede(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.add_css_class("lc-lede");
    label.set_xalign(0.0);
    label.set_wrap(true);
    label.set_max_width_chars(56);
    label
}

// ---------------------------------------------------------------------------
// Form controls
// ---------------------------------------------------------------------------

fn format_value(value: f64, digits: u32) -> String {
    if digits == 0 {
        format!("{}", value.round() as i64)
    } else {
        let digits = digits as usize;
        format!("{value:.digits$}")
    }
}

/// A styled on/off switch wired to `on_change`.
pub fn switch_control(active: bool, on_change: impl Fn(bool) + 'static) -> gtk::Switch {
    let switch = gtk::Switch::new();
    switch.add_css_class("lc-switch");
    switch.set_valign(gtk::Align::Center);
    switch.set_active(active);
    switch.connect_active_notify(move |switch| on_change(switch.is_active()));
    switch
}

/// A −/value/+ stepper with no native spin arrows.
pub fn stepper(
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    digits: u32,
    on_change: impl Fn(f64) + 'static,
) -> gtk::Box {
    let container = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    container.add_css_class("lc-stepper");
    container.set_valign(gtk::Align::Center);

    let current = Rc::new(Cell::new(value));
    let label = gtk::Label::new(Some(&format_value(value, digits)));
    label.add_css_class("lc-mono");
    label.add_css_class("lc-stepper-value");
    label.set_width_chars(4);

    let minus = gtk::Button::with_label("\u{2212}");
    minus.add_css_class("lc-step-btn");
    minus.set_tooltip_text(Some("Decrease"));
    let plus = gtk::Button::with_label("+");
    plus.add_css_class("lc-step-btn");
    plus.set_tooltip_text(Some("Increase"));

    let on_change = Rc::new(on_change);
    {
        let current = current.clone();
        let label = label.clone();
        let on_change = on_change.clone();
        minus.connect_clicked(move |_| {
            let next = (current.get() - step).max(min);
            current.set(next);
            label.set_text(&format_value(next, digits));
            on_change(next);
        });
    }
    {
        let current = current.clone();
        let label = label.clone();
        plus.connect_clicked(move |_| {
            let next = (current.get() + step).min(max);
            current.set(next);
            label.set_text(&format_value(next, digits));
            on_change(next);
        });
    }

    container.append(&minus);
    container.append(&label);
    container.append(&plus);
    container
}

/// An exclusive segmented control; `on_change` fires with the chosen index.
pub fn segmented(options: &[&str], selected: usize, on_change: impl Fn(usize) + 'static) -> gtk::Box {
    let container = gtk::Box::new(gtk::Orientation::Horizontal, 1);
    container.add_css_class("lc-seg");
    container.set_valign(gtk::Align::Center);
    let on_change = Rc::new(on_change);
    let mut first: Option<gtk::ToggleButton> = None;
    for (index, option) in options.iter().enumerate() {
        let button = gtk::ToggleButton::with_label(option);
        button.add_css_class("lc-seg-btn");
        match &first {
            Some(first) => button.set_group(Some(first)),
            None => first = Some(button.clone()),
        }
        button.set_active(index == selected);
        let on_change = on_change.clone();
        button.connect_toggled(move |button| {
            if button.is_active() {
                on_change(index);
            }
        });
        container.append(&button);
    }
    container
}

/// A styled dropdown for a short list of mutually exclusive options.
pub fn dropdown(options: &[&str], selected: u32, on_change: impl Fn(usize) + 'static) -> gtk::DropDown {
    let dropdown = gtk::DropDown::from_strings(options);
    dropdown.add_css_class("lc-field");
    dropdown.add_css_class("lc-dropdown");
    dropdown.set_valign(gtk::Align::Center);
    dropdown.set_selected(selected);
    dropdown.connect_selected_notify(move |dropdown| on_change(dropdown.selected() as usize));
    dropdown
}

/// A bordered text field; `mono` selects the mono treatment for technical
/// values such as hosts, ports and model ids.
pub fn text_field(
    text: &str,
    placeholder: &str,
    mono: bool,
    on_change: impl Fn(String) + 'static,
) -> gtk::Entry {
    let entry = gtk::Entry::new();
    entry.add_css_class("lc-field");
    if mono {
        entry.add_css_class("lc-mono");
    }
    entry.set_text(text);
    if !placeholder.is_empty() {
        entry.set_placeholder_text(Some(placeholder));
    }
    entry.connect_changed(move |entry| on_change(entry.text().to_string()));
    entry
}

/// A password field with a 30px reveal toggle.
pub fn password_field(text: &str, on_change: impl Fn(String) + 'static) -> gtk::Box {
    let container = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    container.add_css_class("lc-password");

    let entry = gtk::Entry::new();
    entry.add_css_class("lc-field");
    entry.add_css_class("lc-mono");
    entry.set_hexpand(true);
    entry.set_visibility(false);
    entry.set_placeholder_text(Some("Not set"));
    entry.set_text(text);
    entry.connect_changed(move |entry| on_change(entry.text().to_string()));

    let eye = gtk::Button::from_icon_name("lc-view-reveal-symbolic");
    eye.add_css_class("lc-icon-btn");
    eye.add_css_class("lc-eye");
    eye.set_tooltip_text(Some("Reveal password"));
    {
        let entry = entry.clone();
        let revealed = Cell::new(false);
        eye.connect_clicked(move |eye| {
            let show = !revealed.get();
            revealed.set(show);
            entry.set_visibility(show);
            eye.set_icon_name(if show {
                "lc-view-conceal-symbolic"
            } else {
                "lc-view-reveal-symbolic"
            });
            eye.set_tooltip_text(Some(if show {
                "Hide password"
            } else {
                "Reveal password"
            }));
        });
    }

    container.append(&entry);
    container.append(&eye);
    container
}

/// A soft-orange note with an icon, used for guidance under a form.
pub fn note(icon: &str, text: &str) -> gtk::Box {
    let container = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    container.add_css_class("lc-note");
    let image = gtk::Image::from_icon_name(icon);
    image.set_pixel_size(14);
    image.add_css_class("lc-note-icon");
    image.set_valign(gtk::Align::Start);
    container.append(&image);
    let label = gtk::Label::new(Some(text));
    label.add_css_class("lc-note-text");
    label.set_wrap(true);
    label.set_xalign(0.0);
    label.set_hexpand(true);
    container.append(&label);
    container
}

/// A small 11px label placed above a field (the host/port pair).
pub fn mini_label(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.add_css_class("lc-mini-label");
    label.set_xalign(0.0);
    label
}
