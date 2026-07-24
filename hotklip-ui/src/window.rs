use crate::icons;
use adw::prelude::*;
use gtk::gdk;
use gtk::glib;
use gtk4 as gtk;
use hotklip_common::types::ClipboardEntry;
use libadwaita as adw;
use log::error;
use std::cell::Cell;
use std::rc::Rc;

const TOOLBAR_ICON_SIZE: i32 = 16;
const ROW_ICON_SIZE: i32 = 18;

/// Create the main popup window with the clipboard history UI.
pub fn create_window(app: &adw::Application) -> adw::ApplicationWindow {
    let win = adw::ApplicationWindow::builder()
        .application(app)
        .title("Clipboard History")
        .default_width(420)
        .default_height(520)
        .resizable(true)
        .build();

    // Remove titlebar for a popup feel
    win.set_decorated(false);

    // Make it appear as a popup/dialog
    win.set_deletable(true);

    // Apply CSS styling
    let css_provider = gtk::CssProvider::new();
    css_provider.load_from_data(include_str!("style.css"));
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &css_provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    } else {
        error!("Unable to load UI styling: no display is available");
    }

    // Main vertical box
    let main_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    main_box.add_css_class("main-container");

    // --- Header bar (minimal, popup style) ---
    let header = adw::HeaderBar::builder()
        .title_widget(&gtk::Label::new(Some("Clipboard History")))
        .css_classes(vec!["flat"])
        .build();

    // Clear all button
    let clear_btn = gtk::Button::builder()
        .tooltip_text("Clear non-starred history")
        .css_classes(vec!["flat"])
        .build();
    clear_btn.set_child(Some(&icons::load_icon("clear", TOOLBAR_ICON_SIZE)));

    // Pause button
    let pause_btn = gtk::Button::builder()
        .tooltip_text("Pause clipboard monitoring")
        .css_classes(vec!["flat"])
        .build();
    pause_btn.set_child(Some(&icons::load_icon("pause", TOOLBAR_ICON_SIZE)));

    header.pack_start(&pause_btn);
    header.pack_end(&clear_btn);
    main_box.append(&header);

    let paused = Rc::new(Cell::new(false));
    let paused_button = paused.clone();
    pause_btn.connect_clicked(move |button| {
        let next_paused = !paused_button.get();
        if dbus_set_paused(next_paused) {
            paused_button.set(next_paused);
            button.set_child(Some(&icons::load_icon(
                if next_paused { "play" } else { "pause" },
                TOOLBAR_ICON_SIZE,
            )));
            button.set_tooltip_text(Some(if next_paused {
                "Resume clipboard monitoring"
            } else {
                "Pause clipboard monitoring"
            }));
        }
    });

    // --- Search bar ---
    let search_entry = gtk::SearchEntry::builder()
        .placeholder_text("Search clipboard history…")
        .margin_start(12)
        .margin_end(12)
        .margin_top(4)
        .margin_bottom(8)
        .build();
    search_entry.add_css_class("search-entry");
    main_box.append(&search_entry);

    // --- Scrollable list of clipboard entries ---
    let scrolled = gtk::ScrolledWindow::builder()
        .vexpand(true)
        .hexpand(true)
        .margin_start(8)
        .margin_end(8)
        .margin_bottom(8)
        .build();

    let list_box = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::Single)
        .css_classes(vec!["boxed-list"])
        .build();

    // Placeholder when empty
    list_box.set_placeholder(Some(
        &gtk::Label::builder()
            .label("No clipboard history yet.\nCopy something to get started!")
            .justify(gtk::Justification::Center)
            .margin_top(40)
            .margin_bottom(40)
            .css_classes(vec!["dim-label"])
            .build(),
    ));

    scrolled.set_child(Some(&list_box));
    main_box.append(&scrolled);

    // --- Status bar ---
    let status_label = gtk::Label::builder()
        .label("Ready")
        .css_classes(vec!["dim-label", "caption"])
        .margin_start(12)
        .margin_bottom(6)
        .halign(gtk::Align::Start)
        .build();
    main_box.append(&status_label);

    win.set_content(Some(&main_box));

    // --- Load initial data & auto-refresh timer ---
    let list_box_ref = list_box.clone();
    let status_ref = status_label.clone();
    let search_ref = search_entry.clone();

    // Periodic auto-refresh every 1 second when window is visible
    let list_box_timer = list_box.clone();
    let status_timer = status_label.clone();
    let search_timer = search_entry.clone();
    let win_timer = win.clone();

    glib::timeout_add_local(std::time::Duration::from_millis(1000), move || {
        if win_timer.is_visible() {
            let query = search_timer.text().to_string();
            let q = if query.trim().is_empty() {
                None
            } else {
                Some(query)
            };
            load_clipboard_history(&list_box_timer, &status_timer, q.as_deref());
        }
        glib::ControlFlow::Continue
    });

    // Load data on map (when window becomes visible)
    win.connect_map(glib::clone!(
        #[weak]
        list_box_ref,
        #[weak]
        status_ref,
        #[weak]
        search_ref,
        move |_| {
            let query = search_ref.text().to_string();
            let q = if query.trim().is_empty() {
                None
            } else {
                Some(query)
            };
            load_clipboard_history(&list_box_ref, &status_ref, q.as_deref());
        }
    ));

    // --- Search handler ---
    let list_box_search = list_box.clone();
    let status_search = status_label.clone();
    search_entry.connect_search_changed(glib::clone!(
        #[weak]
        list_box_search,
        #[weak]
        status_search,
        move |entry| {
            let query = entry.text().to_string();
            let q = if query.trim().is_empty() {
                None
            } else {
                Some(query)
            };
            load_clipboard_history(&list_box_search, &status_search, q.as_deref());
        }
    ));

    // --- Clear button handler ---
    let list_box_clear = list_box.clone();
    let status_clear = status_label.clone();
    clear_btn.connect_clicked(glib::clone!(
        #[weak]
        list_box_clear,
        #[weak]
        status_clear,
        move |_| {
            clear_history(&list_box_clear, &status_clear);
        }
    ));

    // --- Keyboard handling ---
    let key_controller = gtk::EventControllerKey::new();
    let win_key = win.clone();
    let search_key = search_entry.clone();
    key_controller.connect_key_pressed(move |_, key, _, modifier| {
        match key {
            gdk::Key::Escape => {
                // Hide window on Escape
                win_key.set_visible(false);
                glib::Propagation::Stop
            }
            gdk::Key::f if modifier.contains(gdk::ModifierType::CONTROL_MASK) => {
                // Ctrl+F focuses search
                search_key.grab_focus();
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
        }
    });
    win.add_controller(key_controller);

    // --- Row activation (Enter/click to paste) ---
    list_box.connect_row_activated(glib::clone!(
        #[weak]
        win,
        move |_, row| {
            if let Some(id) = get_row_entry_id(row) {
                paste_entry(&id);
                win.set_visible(false);
            }
        }
    ));

    // Focus search on open
    win.connect_show(glib::clone!(
        #[weak]
        search_entry,
        move |_| {
            search_entry.grab_focus();
        }
    ));

    win
}

/// Load clipboard history from the daemon via D-Bus and populate the list.
fn load_clipboard_history(list_box: &gtk::ListBox, status: &gtk::Label, query: Option<&str>) {
    // Call D-Bus synchronously (we're on the GTK main thread, keep it simple for MVP)
    let entries = match query {
        Some(q) => dbus_search(q),
        None => dbus_get_history(50, 0),
    };

    match entries {
        Ok(entries) => {
            let count = entries.len();

            // The periodic refresh runs while the pointer may be over a row. Avoid
            // replacing unchanged widgets, which would clear selection and cancel
            // button presses currently being delivered by GTK.
            if history_matches_rows(list_box, &entries) {
                status.set_text(&format!("{} items", count));
                return;
            }

            while let Some(child) = list_box.first_child() {
                list_box.remove(&child);
            }

            for entry in entries {
                let row = create_entry_row(&entry, list_box, status);
                list_box.append(&row);
            }
            status.set_text(&format!("{} items", count));
        }
        Err(e) => {
            status.set_text(&format!("Error: {}", e));
            error!("Failed to load history: {}", e);

            // Show error in list
            let label = gtk::Label::builder()
                .label(&format!(
                    "Could not connect to daemon.\nIs hotklip-daemon running?\n\n{}",
                    e
                ))
                .justify(gtk::Justification::Center)
                .margin_top(20)
                .margin_bottom(20)
                .wrap(true)
                .css_classes(vec!["dim-label"])
                .build();
            let row = gtk::ListBoxRow::new();
            row.set_child(Some(&label));
            row.set_activatable(false);
            list_box.append(&row);
        }
    }
}

fn history_matches_rows(list_box: &gtk::ListBox, entries: &[ClipboardEntry]) -> bool {
    let mut child = list_box.first_child();

    for entry in entries {
        let Some(row_widget) = child else {
            return false;
        };
        let Ok(row) = row_widget.downcast::<gtk::ListBoxRow>() else {
            return false;
        };

        if row.widget_name() != entry.id || row.has_css_class("starred") != entry.is_pinned {
            return false;
        }

        child = row.next_sibling();
    }

    child.is_none()
}

/// Create a visual row for a clipboard entry.
fn create_entry_row(
    entry: &ClipboardEntry,
    list_box: &gtk::ListBox,
    status: &gtk::Label,
) -> gtk::ListBoxRow {
    let row = gtk::ListBoxRow::builder()
        .css_classes(vec!["entry-row"])
        .build();

    row.set_widget_name(&entry.id);
    if entry.is_pinned {
        row.add_css_class("starred");
    }

    let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    hbox.set_margin_start(8);
    hbox.set_margin_end(8);
    hbox.set_margin_top(6);
    hbox.set_margin_bottom(6);

    // Content type icon (embedded SVG, no OS theme dependency)
    let icon_name = match entry.content_type {
        hotklip_common::types::ContentType::Text => "text",
        hotklip_common::types::ContentType::Html => "html",
        hotklip_common::types::ContentType::Image => "image",
        hotklip_common::types::ContentType::File => "file",
        hotklip_common::types::ContentType::Audio => "audio",
        hotklip_common::types::ContentType::Video => "video",
        hotklip_common::types::ContentType::Other => "other",
    };

    let icon = icons::load_icon(icon_name, ROW_ICON_SIZE);
    icon.add_css_class("dim-label");
    hbox.append(&icon);

    // Preview / content area
    let content_box = gtk::Box::new(gtk::Orientation::Vertical, 2);
    content_box.set_hexpand(true);

    // Image preview if available
    if entry.content_type == hotklip_common::types::ContentType::Image {
        if let Some(ref preview_path) = entry.preview_path {
            let path = std::path::Path::new(preview_path);
            if path.exists() {
                let picture = gtk::Picture::for_filename(preview_path);
                picture.set_can_shrink(true);
                picture.set_size_request(-1, 80);
                picture.add_css_class("preview-image");
                content_box.append(&picture);
            }
        }
    }

    // Text preview
    let preview_text = entry.display_preview();
    let label = gtk::Label::builder()
        .label(&preview_text)
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .max_width_chars(50)
        .lines(3)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .css_classes(vec!["entry-text"])
        .build();
    content_box.append(&label);

    // Timestamp
    let time_label = gtk::Label::builder()
        .label(&format_timestamp(&entry.created_at))
        .xalign(0.0)
        .css_classes(vec!["dim-label", "caption"])
        .build();
    content_box.append(&time_label);

    hbox.append(&content_box);

    // Action buttons (star, delete)
    let actions_box = gtk::Box::new(gtk::Orientation::Vertical, 4);
    actions_box.set_valign(gtk::Align::Center);

    // Star button — embedded SVG icon
    let pin_btn = gtk::Button::builder()
        .tooltip_text(if entry.is_pinned { "Unstar" } else { "Star" })
        .css_classes(vec!["flat", "circular"])
        .build();
    pin_btn.set_child(Some(&icons::load_icon(
        if entry.is_pinned {
            "pinned"
        } else {
            "unpinned"
        },
        TOOLBAR_ICON_SIZE,
    )));

    let entry_id_pin = entry.id.clone();
    let is_pinned = entry.is_pinned;
    let list_box_pin = list_box.clone();
    let status_pin = status.clone();
    let pin_btn_refresh = pin_btn.clone();
    pin_btn.connect_clicked(move |_| {
        pin_btn_refresh.set_sensitive(false);
        if is_pinned {
            dbus_unpin(&entry_id_pin);
        } else {
            dbus_pin(&entry_id_pin);
        }
        let list_box_pin = list_box_pin.clone();
        let status_pin = status_pin.clone();
        glib::idle_add_local_once(move || {
            load_clipboard_history(&list_box_pin, &status_pin, None);
        });
    });
    actions_box.append(&pin_btn);

    // Delete button
    let del_btn = gtk::Button::builder()
        .tooltip_text("Delete")
        .css_classes(vec!["flat", "circular"])
        .build();
    del_btn.set_child(Some(&icons::load_icon("trash", TOOLBAR_ICON_SIZE)));

    let entry_id_del = entry.id.clone();
    let list_box_del = list_box.clone();
    let status_del = status.clone();
    let del_btn_refresh = del_btn.clone();
    del_btn.connect_clicked(move |_| {
        del_btn_refresh.set_sensitive(false);
        dbus_delete(&entry_id_del);
        let list_box_del = list_box_del.clone();
        let status_del = status_del.clone();
        glib::idle_add_local_once(move || {
            load_clipboard_history(&list_box_del, &status_del, None);
        });
    });
    actions_box.append(&del_btn);

    hbox.append(&actions_box);
    row.set_child(Some(&hbox));
    row
}

/// Get the entry ID stored on a row widget.
fn get_row_entry_id(row: &gtk::ListBoxRow) -> Option<String> {
    let id = row.widget_name().to_string();
    (!id.is_empty()).then_some(id)
}

/// Format a timestamp for display.
fn format_timestamp(iso: &str) -> String {
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(iso) {
        let local = dt.with_timezone(&chrono::Local);
        let now = chrono::Local::now();
        let diff = now.signed_duration_since(local);

        if diff.num_seconds() < 60 {
            "Just now".to_string()
        } else if diff.num_minutes() < 60 {
            format!("{}m ago", diff.num_minutes())
        } else if diff.num_hours() < 24 {
            format!("{}h ago", diff.num_hours())
        } else {
            local.format("%b %d, %H:%M").to_string()
        }
    } else {
        iso.to_string()
    }
}

// ---------------------------------------------------------------------------
// D-Bus client calls via native zbus blocking connection
// ---------------------------------------------------------------------------

struct DaemonProxy<'a>(zbus::blocking::Proxy<'a>);

impl<'a> DaemonProxy<'a> {
    fn new(conn: &'a zbus::blocking::Connection) -> Result<Self, String> {
        zbus::blocking::Proxy::new(
            conn,
            hotklip_common::paths::DBUS_NAME,
            hotklip_common::paths::DBUS_PATH,
            "com.hotklip.Daemon",
        )
        .map(DaemonProxy)
        .map_err(|e| format!("Could not connect to daemon: {}", e))
    }

    fn get_history(&self, limit: u32, offset: u32) -> Result<Vec<ClipboardEntry>, String> {
        let json: String = self
            .0
            .call("GetHistory", &(limit, offset))
            .map_err(|e| format!("D-Bus call error: {}", e))?;
        serde_json::from_str(&json).map_err(|e| format!("JSON parse error: {}", e))
    }

    fn search(&self, query: &str) -> Result<Vec<ClipboardEntry>, String> {
        let json: String = self
            .0
            .call("Search", &(query,))
            .map_err(|e| format!("D-Bus call error: {}", e))?;
        serde_json::from_str(&json).map_err(|e| format!("JSON parse error: {}", e))
    }

    fn pin_entry(&self, id: &str) {
        let _: Result<bool, _> = self.0.call("PinEntry", &(id,));
    }

    fn unpin_entry(&self, id: &str) {
        let _: Result<bool, _> = self.0.call("UnpinEntry", &(id,));
    }

    fn delete_entry(&self, id: &str) {
        let _: Result<bool, _> = self.0.call("DeleteEntry", &(id,));
    }

    fn clear_history(&self) {
        let _: Result<u64, _> = self.0.call("ClearHistory", &());
    }

    fn set_paused(&self, paused: bool) -> bool {
        let result: Result<(), _> = self.0.call("SetPaused", &(paused,));
        result.is_ok()
    }

    fn get_entry_content(&self, id: &str) -> String {
        self.0.call("GetEntryContent", &(id,)).unwrap_or_default()
    }

    fn get_entry_blob_path(&self, id: &str) -> String {
        self.0.call("GetEntryBlobPath", &(id,)).unwrap_or_default()
    }
}

fn with_proxy<F, R>(f: F) -> Result<R, String>
where
    F: FnOnce(&DaemonProxy) -> Result<R, String>,
{
    let conn =
        zbus::blocking::Connection::session().map_err(|e| format!("Session D-Bus error: {}", e))?;
    let proxy = DaemonProxy::new(&conn)?;
    f(&proxy)
}

fn dbus_get_history(limit: u32, offset: u32) -> Result<Vec<ClipboardEntry>, String> {
    with_proxy(|proxy| proxy.get_history(limit, offset))
}

fn dbus_search(query: &str) -> Result<Vec<ClipboardEntry>, String> {
    with_proxy(|proxy| proxy.search(query))
}

fn dbus_pin(id: &str) {
    let _ = with_proxy(|proxy| {
        proxy.pin_entry(id);
        Ok(())
    });
}

fn dbus_unpin(id: &str) {
    let _ = with_proxy(|proxy| {
        proxy.unpin_entry(id);
        Ok(())
    });
}

fn dbus_delete(id: &str) {
    let _ = with_proxy(|proxy| {
        proxy.delete_entry(id);
        Ok(())
    });
}

fn dbus_set_paused(paused: bool) -> bool {
    with_proxy(|proxy| Ok(proxy.set_paused(paused))).unwrap_or(false)
}

fn clear_history(list_box: &gtk::ListBox, status: &gtk::Label) {
    let _ = with_proxy(|proxy| {
        proxy.clear_history();
        Ok(())
    });
    load_clipboard_history(list_box, status, None);
}

/// Paste an entry: set it to clipboard, then simulate Ctrl+V.
fn paste_entry(id: &str) {
    let content = with_proxy(|proxy| Ok(proxy.get_entry_content(id))).unwrap_or_default();
    let blob_path = with_proxy(|proxy| Ok(proxy.get_entry_blob_path(id))).unwrap_or_default();

    let session = hotklip_common::paths::session_type();
    if !blob_path.is_empty() {
        if std::path::Path::new(&blob_path).is_file() {
            let _ = paste_image_to_clipboard(&blob_path, &session);
        } else {
            error!("Clipboard image cache is unavailable: {}", blob_path);
        }
    } else if !content.is_empty() {
        let _ = paste_text_to_clipboard(&content, &session);
    }
}

fn paste_text_to_clipboard(text: &str, session: &str) -> bool {
    use std::io::Write;
    use std::process::Command;

    let command_result = if session == "wayland" {
        Command::new("wl-copy")
            .stdin(std::process::Stdio::piped())
            .spawn()
    } else {
        Command::new("xclip")
            .arg("-selection")
            .arg("clipboard")
            .stdin(std::process::Stdio::piped())
            .spawn()
    };

    let mut child = match command_result {
        Ok(child) => child,
        Err(e) => {
            error!("Unable to start clipboard helper: {}", e);
            return false;
        }
    };
    if let Some(mut stdin) = child.stdin.take() {
        if let Err(e) = stdin.write_all(text.as_bytes()) {
            error!("Unable to write clipboard content: {}", e);
            return false;
        }
    }
    match child.wait() {
        Ok(status) if status.success() => {}
        Ok(status) => {
            error!("Clipboard helper exited unsuccessfully: {}", status);
            return false;
        }
        Err(e) => {
            error!("Unable to wait for clipboard helper: {}", e);
            return false;
        }
    }

    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(100));
        let _ = std::process::Command::new("xdotool")
            .args(["key", "--clearmodifiers", "ctrl+v"])
            .output();
    });
    true
}

fn paste_image_to_clipboard(blob_path: &str, session: &str) -> bool {
    use std::process::Command;

    if session == "wayland" {
        let data = match std::fs::read(blob_path) {
            Ok(data) if !data.is_empty() => data,
            Ok(_) => {
                error!("Clipboard image cache is empty: {}", blob_path);
                return false;
            }
            Err(e) => {
                error!("Unable to read clipboard image: {}", e);
                return false;
            }
        };
        let mut child = match Command::new("wl-copy")
            .arg("--type")
            .arg("image/png")
            .stdin(std::process::Stdio::piped())
            .spawn()
        {
            Ok(child) => child,
            Err(e) => {
                error!("Unable to start wl-copy: {}", e);
                return false;
            }
        };
        if let Some(mut stdin) = child.stdin.take() {
            use std::io::Write;
            if let Err(e) = stdin.write_all(&data) {
                error!("Unable to write image to clipboard: {}", e);
                return false;
            }
        }
        match child.wait() {
            Ok(status) if status.success() => {}
            Ok(status) => {
                error!("wl-copy exited unsuccessfully: {}", status);
                return false;
            }
            Err(e) => {
                error!("Unable to wait for wl-copy: {}", e);
                return false;
            }
        }
    } else {
        let status = match Command::new("xclip")
            .arg("-selection")
            .arg("clipboard")
            .arg("-t")
            .arg("image/png")
            .arg("-i")
            .arg(blob_path)
            .status()
        {
            Ok(status) => status,
            Err(e) => {
                error!("Unable to start xclip: {}", e);
                return false;
            }
        };
        if !status.success() {
            error!("xclip exited unsuccessfully: {}", status);
            return false;
        }
    }

    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(100));
        let _ = std::process::Command::new("xdotool")
            .args(["key", "--clearmodifiers", "ctrl+v"])
            .output();
    });
    true
}
