//! Bundled assets: fonts, the app icon and the global stylesheet.
//!
//! Link Code never relies on the system theme. The brand families (Inter Tight
//! for UI, JetBrains Mono for code) are embedded in the binary and written to
//! `~/.local/share/fonts` on first run, where fontconfig picks them up, then
//! referenced by name from the stylesheet. That keeps the look identical on a
//! bare XFCE box and on a fully themed GNOME 46 desktop, without shipping a
//! font package.
//!
//! GTK's CSS dialect has no `@font-face` rule, so the fonts must reach Pango
//! through fontconfig instead of the style sheet.

use std::path::PathBuf;

use gtk::gdk;
use gtk::glib;

use link_core::config as config_paths;

/// Embedded font files: `(file name, bytes)`.
pub const FONTS: &[(&str, &[u8])] = &[
    (
        "InterTight-Regular.ttf",
        include_bytes!("../resources/fonts/InterTight-Regular.ttf"),
    ),
    (
        "InterTight-Medium.ttf",
        include_bytes!("../resources/fonts/InterTight-Medium.ttf"),
    ),
    (
        "InterTight-SemiBold.ttf",
        include_bytes!("../resources/fonts/InterTight-SemiBold.ttf"),
    ),
    (
        "JetBrainsMono-Regular.ttf",
        include_bytes!("../resources/fonts/JetBrainsMono-Regular.ttf"),
    ),
    (
        "JetBrainsMono-Medium.ttf",
        include_bytes!("../resources/fonts/JetBrainsMono-Medium.ttf"),
    ),
    (
        "JetBrainsMono-Bold.ttf",
        include_bytes!("../resources/fonts/JetBrainsMono-Bold.ttf"),
    ),
];

/// The Link Code logo mark, used in the header bar and as the app icon.
pub const LOGO_SVG: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64">
  <rect width="64" height="64" rx="14" fill="#13110f"/>
  <path d="M32 12 L44 34 L38 34 L38 52 L26 52 L26 34 L20 34 Z" fill="#f2905f"/>
  <rect x="18" y="20" width="28" height="5" rx="2.5" fill="#f2905f" opacity="0.55"/>
</svg>
"##;

/// Write the embedded fonts into the user's fontconfig directory and return it.
///
/// `~/.local/share/fonts` is scanned by fontconfig by default, so the families
/// become resolvable by name for Pango/GTK.
pub fn install_fonts() -> PathBuf {
    let dir = glib::user_data_dir().join("fonts");
    if std::fs::create_dir_all(&dir).is_err() {
        return dir;
    }
    let mut wrote_any = false;
    for (name, bytes) in FONTS {
        let path = dir.join(name);
        let needs_write = match std::fs::metadata(&path) {
            Ok(meta) => meta.len() != bytes.len() as u64,
            Err(_) => true,
        };
        if needs_write {
            match std::fs::write(&path, bytes) {
                Ok(()) => wrote_any = true,
                Err(error) => {
                    tracing::warn!(?error, path = %path.display(), "could not install a bundled font")
                }
            }
        }
    }
    // Refresh fontconfig's cache for the directory we just populated. This is
    // best-effort: without `fc-cache` the fonts still resolve on the next login.
    if wrote_any {
        let _ = std::process::Command::new("fc-cache")
            .arg("-f")
            .arg(&dir)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
    dir
}

/// Embedded symbolic icons: `(file name, bytes)`. They are written to a
/// private icon-theme folder and registered on the display search path, so
/// the whole app draws from this one 1.7px-stroke set (`lc-` prefix keeps
/// them from colliding with the stock theme).
pub const ICONS: &[(&str, &[u8])] = &[
    (
        "lc-accessories-text-editor-symbolic.svg",
        include_bytes!("../resources/icons/lc-accessories-text-editor-symbolic.svg"),
    ),
    (
        "lc-applications-engineering-symbolic.svg",
        include_bytes!("../resources/icons/lc-applications-engineering-symbolic.svg"),
    ),
    (
        "lc-applications-graphics-symbolic.svg",
        include_bytes!("../resources/icons/lc-applications-graphics-symbolic.svg"),
    ),
    (
        "lc-applications-internet-symbolic.svg",
        include_bytes!("../resources/icons/lc-applications-internet-symbolic.svg"),
    ),
    (
        "lc-applications-science-symbolic.svg",
        include_bytes!("../resources/icons/lc-applications-science-symbolic.svg"),
    ),
    (
        "lc-applications-system-symbolic.svg",
        include_bytes!("../resources/icons/lc-applications-system-symbolic.svg"),
    ),
    (
        "lc-changes-prevent-symbolic.svg",
        include_bytes!("../resources/icons/lc-changes-prevent-symbolic.svg"),
    ),
    (
        "lc-document-edit-symbolic.svg",
        include_bytes!("../resources/icons/lc-document-edit-symbolic.svg"),
    ),
    (
        "lc-document-open-recent-symbolic.svg",
        include_bytes!("../resources/icons/lc-document-open-recent-symbolic.svg"),
    ),
    (
        "lc-edit-copy-symbolic.svg",
        include_bytes!("../resources/icons/lc-edit-copy-symbolic.svg"),
    ),
    (
        "lc-edit-delete-symbolic.svg",
        include_bytes!("../resources/icons/lc-edit-delete-symbolic.svg"),
    ),
    (
        "lc-edit-paste-symbolic.svg",
        include_bytes!("../resources/icons/lc-edit-paste-symbolic.svg"),
    ),
    (
        "lc-emblem-system-symbolic.svg",
        include_bytes!("../resources/icons/lc-emblem-system-symbolic.svg"),
    ),
    (
        "lc-folder-symbolic.svg",
        include_bytes!("../resources/icons/lc-folder-symbolic.svg"),
    ),
    (
        "lc-folder-download-symbolic.svg",
        include_bytes!("../resources/icons/lc-folder-download-symbolic.svg"),
    ),
    (
        "lc-folder-open-symbolic.svg",
        include_bytes!("../resources/icons/lc-folder-open-symbolic.svg"),
    ),
    (
        "lc-go-down-symbolic.svg",
        include_bytes!("../resources/icons/lc-go-down-symbolic.svg"),
    ),
    (
        "lc-go-next-symbolic.svg",
        include_bytes!("../resources/icons/lc-go-next-symbolic.svg"),
    ),
    (
        "lc-go-previous-symbolic.svg",
        include_bytes!("../resources/icons/lc-go-previous-symbolic.svg"),
    ),
    (
        "lc-help-about-symbolic.svg",
        include_bytes!("../resources/icons/lc-help-about-symbolic.svg"),
    ),
    (
        "lc-list-add-symbolic.svg",
        include_bytes!("../resources/icons/lc-list-add-symbolic.svg"),
    ),
    (
        "lc-media-playback-start-symbolic.svg",
        include_bytes!("../resources/icons/lc-media-playback-start-symbolic.svg"),
    ),
    (
        "lc-media-playback-stop-symbolic.svg",
        include_bytes!("../resources/icons/lc-media-playback-stop-symbolic.svg"),
    ),
    (
        "lc-network-workgroup-symbolic.svg",
        include_bytes!("../resources/icons/lc-network-workgroup-symbolic.svg"),
    ),
    (
        "lc-object-select-symbolic.svg",
        include_bytes!("../resources/icons/lc-object-select-symbolic.svg"),
    ),
    (
        "lc-preferences-system-symbolic.svg",
        include_bytes!("../resources/icons/lc-preferences-system-symbolic.svg"),
    ),
    (
        "lc-security-high-symbolic.svg",
        include_bytes!("../resources/icons/lc-security-high-symbolic.svg"),
    ),
    (
        "lc-sidebar-show-symbolic.svg",
        include_bytes!("../resources/icons/lc-sidebar-show-symbolic.svg"),
    ),
    (
        "lc-sparkle-symbolic.svg",
        include_bytes!("../resources/icons/lc-sparkle-symbolic.svg"),
    ),
    (
        "lc-starred-symbolic.svg",
        include_bytes!("../resources/icons/lc-starred-symbolic.svg"),
    ),
    (
        "lc-system-search-symbolic.svg",
        include_bytes!("../resources/icons/lc-system-search-symbolic.svg"),
    ),
    (
        "lc-user-trash-symbolic.svg",
        include_bytes!("../resources/icons/lc-user-trash-symbolic.svg"),
    ),
    (
        "lc-utilities-system-monitor-symbolic.svg",
        include_bytes!("../resources/icons/lc-utilities-system-monitor-symbolic.svg"),
    ),
    (
        "lc-utilities-terminal-symbolic.svg",
        include_bytes!("../resources/icons/lc-utilities-terminal-symbolic.svg"),
    ),
    (
        "lc-view-conceal-symbolic.svg",
        include_bytes!("../resources/icons/lc-view-conceal-symbolic.svg"),
    ),
    (
        "lc-view-grid-symbolic.svg",
        include_bytes!("../resources/icons/lc-view-grid-symbolic.svg"),
    ),
    (
        "lc-view-list-symbolic.svg",
        include_bytes!("../resources/icons/lc-view-list-symbolic.svg"),
    ),
    (
        "lc-view-more-symbolic.svg",
        include_bytes!("../resources/icons/lc-view-more-symbolic.svg"),
    ),
    (
        "lc-view-refresh-symbolic.svg",
        include_bytes!("../resources/icons/lc-view-refresh-symbolic.svg"),
    ),
    (
        "lc-view-reveal-symbolic.svg",
        include_bytes!("../resources/icons/lc-view-reveal-symbolic.svg"),
    ),
    (
        "lc-window-close-symbolic.svg",
        include_bytes!("../resources/icons/lc-window-close-symbolic.svg"),
    ),
];

/// Install the bundled app mark and symbolic icon set into a private icon
/// theme directory and add it to the display's theme search path.
///
/// The icons must live under a proper theme layout
/// (`<root>/hicolor/scalable/{actions,apps}/`) for GTK to classify them as
/// symbolic. A flat directory of `*-symbolic.svg` files is *not* detected as
/// symbolic, so `stroke="currentColor"` would resolve to black and the icon
/// would ignore the CSS `color`. `add_search_path` therefore points at the
/// theme root, not the folder holding the SVGs.
pub fn install_icons() -> PathBuf {
    let root = config_paths::data_dir().join("icons");
    let actions = root.join("hicolor/scalable/actions");
    let apps = root.join("hicolor/scalable/apps");
    let _ = std::fs::create_dir_all(&actions);
    let _ = std::fs::create_dir_all(&apps);
    // The brand mark, used as the window/app icon.
    write_if_changed(&apps.join("link-code.svg"), LOGO_SVG.as_bytes());
    // The bundled symbolic set, drawn by every panel below.
    for (name, bytes) in ICONS {
        write_if_changed(&actions.join(name), bytes);
    }
    if let Some(display) = gdk::Display::default() {
        gtk::IconTheme::for_display(&display).add_search_path(&root);
    }
    root
}

/// Write `bytes` to `path` only when the content differs, so a normal launch
/// touches nothing on disk.
fn write_if_changed(path: &std::path::Path, bytes: &[u8]) {
    let needs_write = match std::fs::read(path) {
        Ok(existing) => existing != bytes,
        Err(_) => true,
    };
    if needs_write {
        let _ = std::fs::write(path, bytes);
    }
}

/// The bundled design system, copied verbatim.
pub fn stylesheet() -> String {
    include_str!("../resources/style.css").to_string()
}

/// Install fonts, icons and the stylesheet onto the default display.
pub fn install() {
    install_fonts();
    install_icons();
    let provider = gtk::CssProvider::new();
    provider.load_from_data(&stylesheet());
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

/// Apply the user's appearance preferences.
pub fn apply_preferences(appearance: &link_core::config::AppearanceSettings) {
    let _ = appearance.high_contrast;
    // Force dark through libadwaita rather than pinning `gtk-theme-name` to
    // "Adwaita-dark". The libadwaita theme is applied to the whole display
    // (including the plain `gtk::Window` dialogs), so they inherit this dark
    // palette too; pinning the GTK theme instead imposes a hard 42px floor on
    // the 40px header bar that application CSS cannot override.
    adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
}
