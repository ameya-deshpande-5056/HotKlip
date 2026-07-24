use anyhow::Result;
use hotklip_common::types::{ClipboardEntry, ContentType};
use log::{debug, error, info, warn};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::storage::Storage;

/// Extension from MIME type.
fn ext_from_mime(mime: &str) -> &str {
    match mime {
        "image/png" => "png",
        "image/jpeg" | "image/jpg" => "jpg",
        "image/gif" => "gif",
        "image/svg+xml" => "svg",
        "image/webp" => "webp",
        "image/bmp" => "bmp",
        "audio/mpeg" | "audio/mp3" => "mp3",
        "audio/wav" => "wav",
        "audio/ogg" => "ogg",
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        _ => "bin",
    }
}

/// Detect image MIME type from magic bytes.
fn detect_image_mime(data: &[u8]) -> String {
    if data.len() < 4 {
        return "image/png".to_string();
    }
    if data.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
        "image/png".to_string()
    } else if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg".to_string()
    } else if data.starts_with(b"GIF8") {
        "image/gif".to_string()
    } else if data.starts_with(b"RIFF") && data.len() > 12 && &data[8..12] == b"WEBP" {
        "image/webp".to_string()
    } else if data.starts_with(b"<svg") || data.starts_with(b"<?xml") {
        "image/svg+xml".to_string()
    } else if data.starts_with(&[0x42, 0x4D]) {
        "image/bmp".to_string()
    } else {
        "image/png".to_string()
    }
}

/// Simple non-cryptographic hash for change detection.
fn hash_bytes(data: &[u8]) -> u64 {
    let mut hash: u64 = 5381;
    let len = data.len();
    // Sample first + last 4KB for speed on large blobs
    let sample_end = len.min(4096);
    for &byte in &data[..sample_end] {
        hash = hash.wrapping_mul(33).wrapping_add(byte as u64);
    }
    if len > 8192 {
        for &byte in &data[len - 4096..] {
            hash = hash.wrapping_mul(33).wrapping_add(byte as u64);
        }
    }
    hash ^= len as u64;
    hash
}

fn hash_str(s: &str) -> u64 {
    hash_bytes(s.as_bytes())
}

/// Main clipboard monitoring entry point. Dispatches to X11 or Wayland strategy.
pub async fn monitor_clipboard(
    storage: Arc<Mutex<Storage>>,
    paused: Arc<AtomicBool>,
    max_entries: u32,
    max_blob_size_mb: u32,
    poll_interval_ms: u64,
) -> Result<()> {
    let session = hotklip_common::paths::session_type();
    info!("Starting clipboard monitor (session: {})", session);

    if session == "wayland" {
        monitor_wayland(
            storage,
            paused,
            max_entries,
            max_blob_size_mb,
            poll_interval_ms,
        )
        .await
    } else {
        monitor_x11(
            storage,
            paused,
            max_entries,
            max_blob_size_mb,
            poll_interval_ms,
        )
        .await
    }
}

// ---------------------------------------------------------------------------
// X11: event-driven via XFixes SelectionNotify
// ---------------------------------------------------------------------------

/// Use x11rb + XFixes extension to get clipboard change notifications.
/// Falls back to polling if XFixes is unavailable.
async fn monitor_x11(
    storage: Arc<Mutex<Storage>>,
    paused: Arc<AtomicBool>,
    max_entries: u32,
    max_blob_size_mb: u32,
    poll_interval_ms: u64,
) -> Result<()> {
    info!("Using X11 clipboard monitoring with XFixes events");

    let storage_clone = Arc::clone(&storage);
    let paused_clone = Arc::clone(&paused);
    let res = tokio::task::spawn_blocking(move || {
        run_x11_event_loop(storage_clone, paused_clone, max_entries, max_blob_size_mb)
    })
    .await;

    match res {
        Ok(Err(e)) => {
            warn!(
                "X11 XFixes event loop ended: {}, falling back to polling",
                e
            );
            monitor_poll(
                storage,
                paused,
                max_entries,
                max_blob_size_mb,
                poll_interval_ms,
            )
            .await
        }
        Err(e) => {
            warn!("X11 event thread panicked: {}, falling back to polling", e);
            monitor_poll(
                storage,
                paused,
                max_entries,
                max_blob_size_mb,
                poll_interval_ms,
            )
            .await
        }
        Ok(Ok(())) => Ok(()),
    }
}

/// X11 event loop using XFixes SelectionNotify.
fn run_x11_event_loop(
    storage: Arc<Mutex<Storage>>,
    paused: Arc<AtomicBool>,
    max_entries: u32,
    max_blob_size_mb: u32,
) -> Result<()> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xfixes::{self, ConnectionExt as XFixesConnExt};
    use x11rb::protocol::xproto::*;
    use x11rb::protocol::Event;

    let (conn, screen_num) = x11rb::connect(None)?;
    let screen = &conn.setup().roots[screen_num];

    // Check XFixes extension
    let xfixes_ver = conn.xfixes_query_version(5, 0)?.reply()?;
    info!(
        "XFixes version: {}.{}",
        xfixes_ver.major_version, xfixes_ver.minor_version
    );

    // Get the CLIPBOARD atom
    let clipboard_atom = conn.intern_atom(false, b"CLIPBOARD")?.reply()?.atom;

    // Create a window to receive events
    let win = conn.generate_id()?;
    conn.create_window(
        0,
        win,
        screen.root,
        0,
        0,
        1,
        1,
        0,
        WindowClass::INPUT_ONLY,
        0,
        &CreateWindowAux::new(),
    )?;

    // Select for XFixes clipboard change notifications
    conn.xfixes_select_selection_input(
        win,
        clipboard_atom,
        xfixes::SelectionEventMask::SET_SELECTION_OWNER
            | xfixes::SelectionEventMask::SELECTION_WINDOW_DESTROY
            | xfixes::SelectionEventMask::SELECTION_CLIENT_CLOSE,
    )?;
    conn.flush()?;

    info!("Listening for X11 clipboard change events via XFixes");

    // Create a tokio runtime for async storage access within this blocking thread
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;

    // Debounce: XFixes fires two SET_SELECTION_OWNER events per clipboard change.
    // Ignore events that arrive within 200ms of the last processed one.
    let mut last_process_time: std::time::Instant = std::time::Instant::now();
    let debounce_duration = std::time::Duration::from_millis(200);

    loop {
        let event = conn.wait_for_event()?;
        match event {
            Event::XfixesSelectionNotify(_) => {
                let now = std::time::Instant::now();
                if now.duration_since(last_process_time) < debounce_duration {
                    debug!("XFixes: debounced duplicate event, skipping");
                    continue;
                }
                last_process_time = now;
                debug!("XFixes: clipboard content changed");
                // Small delay to let the clipboard content settle
                std::thread::sleep(std::time::Duration::from_millis(50));
                rt.block_on(async {
                    process_clipboard_change(
                        &storage,
                        "x11",
                        &paused,
                        max_entries,
                        max_blob_size_mb,
                    )
                    .await;
                });
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Wayland: wl-paste --watch for event-driven clipboard monitoring
// ---------------------------------------------------------------------------

/// Use `wl-paste --watch` to get notified of clipboard changes.
/// This is the recommended approach for Wayland since background clipboard
/// access is restricted by the security model.
async fn monitor_wayland(
    storage: Arc<Mutex<Storage>>,
    paused: Arc<AtomicBool>,
    max_entries: u32,
    max_blob_size_mb: u32,
    poll_interval_ms: u64,
) -> Result<()> {
    info!("Using Wayland clipboard monitoring via wl-paste --watch");

    loop {
        let child = tokio::process::Command::new("wl-paste")
            .arg("--watch")
            .arg("sh")
            .arg("-c")
            .arg("printf '\\n'")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn();

        match child {
            Ok(mut proc) => {
                info!("wl-paste --watch started successfully");
                if let Some(stdout) = proc.stdout.take() {
                    use tokio::io::{AsyncBufReadExt, BufReader};
                    let mut lines = BufReader::new(stdout).lines();
                    loop {
                        match lines.next_line().await {
                            Ok(Some(_)) => {
                                process_clipboard_change(
                                    &storage,
                                    "wayland",
                                    &paused,
                                    max_entries,
                                    max_blob_size_mb,
                                )
                                .await;
                            }
                            Ok(None) => break,
                            Err(e) => {
                                warn!("wl-paste read error: {}, restarting...", e);
                                break;
                            }
                        }
                    }
                }
                warn!("wl-paste --watch ended, restarting...");
                tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
            }
            Err(e) => {
                warn!("wl-paste not available ({}), falling back to polling", e);
                monitor_poll(
                    storage,
                    paused,
                    max_entries,
                    max_blob_size_mb,
                    poll_interval_ms,
                )
                .await?;
                break;
            }
        }
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Polling fallback (for environments where events aren't available)
// ---------------------------------------------------------------------------

async fn monitor_poll(
    storage: Arc<Mutex<Storage>>,
    paused: Arc<AtomicBool>,
    max_entries: u32,
    max_blob_size_mb: u32,
    poll_interval_ms: u64,
) -> Result<()> {
    info!("Using polling-based clipboard monitoring (fallback)");
    let session = hotklip_common::paths::session_type();
    let mut last_text_hash: u64 = 0;
    let mut last_image_hash: u64 = 0;

    loop {
        // Check text
        if let Ok(text) = get_clipboard_text(&session).await {
            let text = text.trim().to_string();
            if !text.is_empty() {
                let hash = hash_str(&text);
                if hash != last_text_hash {
                    last_text_hash = hash;
                    store_text_entry(&storage, text, &session, &paused, max_entries).await;
                }
            }
        }

        // Check image
        if let Ok(data) = get_clipboard_image(&session).await {
            if !data.is_empty() {
                let hash = hash_bytes(&data);
                if hash != last_image_hash {
                    last_image_hash = hash;
                    store_image_entry(&storage, data, &paused, max_entries, max_blob_size_mb).await;
                }
            }
        }

        tokio::time::sleep(tokio::time::Duration::from_millis(poll_interval_ms.max(50))).await;
    }
}

// ---------------------------------------------------------------------------
// Shared clipboard processing logic
// ---------------------------------------------------------------------------

/// Process a clipboard change event (called from both X11 and Wayland paths).
async fn process_clipboard_change(
    storage: &Arc<Mutex<Storage>>,
    session: &str,
    paused: &Arc<AtomicBool>,
    max_entries: u32,
    max_blob_size_mb: u32,
) {
    if paused.load(Ordering::Relaxed) {
        return;
    }
    // Try text first
    if let Ok(text) = get_clipboard_text(session).await {
        let text = text.trim().to_string();
        if !text.is_empty() {
            store_text_entry(storage, text, session, paused, max_entries).await;
            return;
        }
    }

    // Try image
    if let Ok(data) = get_clipboard_image(session).await {
        if !data.is_empty() {
            store_image_entry(storage, data, paused, max_entries, max_blob_size_mb).await;
        }
    }
}

async fn store_text_entry(
    storage: &Arc<Mutex<Storage>>,
    text: String,
    session: &str,
    paused: &Arc<AtomicBool>,
    max_entries: u32,
) {
    if paused.load(Ordering::Relaxed) {
        return;
    }
    let mut store = storage.lock().await;

    // Deduplicate: if same text exists, just bump it to top
    if let Ok(Some(existing_id)) = store.find_duplicate_text(&text) {
        info!(
            "Duplicate text copied, moving entry to top ({})",
            existing_id
        );
        let _ = store.touch_entry(&existing_id);
        return;
    }

    let now = chrono::Utc::now().to_rfc3339();
    let id = Uuid::new_v4().to_string();

    // Detect content type
    let (content_type, mime_type) = if text.starts_with("file://")
        || (text.contains('\n')
            && text
                .lines()
                .all(|l| l.trim().is_empty() || l.trim().starts_with("file://")))
    {
        (ContentType::File, "text/uri-list".to_string())
    } else if let Ok(html) = get_clipboard_html(session).await {
        if !html.is_empty() && html.contains('<') {
            (ContentType::Html, "text/html".to_string())
        } else {
            (ContentType::Text, "text/plain".to_string())
        }
    } else {
        (ContentType::Text, "text/plain".to_string())
    };

    let entry = ClipboardEntry {
        id: id.clone(),
        content_type,
        mime_type: mime_type.clone(),
        text_content: Some(text.clone()),
        blob_path: None,
        preview_path: None,
        byte_size: text.len() as u64,
        is_pinned: false,
        is_temporary: true,
        created_at: now.clone(),
        last_used_at: now,
        source_app: None,
    };

    if let Err(e) = store.insert_entry(&entry) {
        error!("Failed to store text entry: {}", e);
    } else {
        let _ = store.enforce_max_entries(max_entries);
        info!(
            "Captured new clipboard entry: [{}] ({} bytes)",
            mime_type,
            text.len()
        );
    }
}

async fn store_image_entry(
    storage: &Arc<Mutex<Storage>>,
    data: Vec<u8>,
    paused: &Arc<AtomicBool>,
    max_entries: u32,
    max_blob_size_mb: u32,
) {
    if paused.load(Ordering::Relaxed) {
        return;
    }
    if data.len() > (max_blob_size_mb as usize).saturating_mul(1024 * 1024) {
        warn!(
            "Skipping clipboard blob larger than {} MiB",
            max_blob_size_mb
        );
        return;
    }
    let mut store = storage.lock().await;
    let mime_type = detect_image_mime(&data);
    let byte_size = data.len() as u64;

    if let Ok(Some(existing_id)) = store.find_duplicate_blob(&mime_type, byte_size) {
        info!(
            "Duplicate image copied, moving entry to top ({})",
            existing_id
        );
        let _ = store.touch_entry(&existing_id);
        return;
    }

    let now = chrono::Utc::now().to_rfc3339();
    let id = Uuid::new_v4().to_string();
    let ext = ext_from_mime(&mime_type);
    let content_type = ContentType::Image;

    let blob_path = store
        .store_blob(&id, &content_type, &data, ext)
        .ok()
        .map(|p| p.to_string_lossy().to_string());

    let preview_path = store
        .generate_preview(&id, &data)
        .ok()
        .flatten()
        .map(|p| p.to_string_lossy().to_string());

    let entry = ClipboardEntry {
        id,
        content_type,
        mime_type: mime_type.clone(),
        text_content: None,
        blob_path,
        preview_path,
        byte_size,
        is_pinned: false,
        is_temporary: true,
        created_at: now.clone(),
        last_used_at: now,
        source_app: None,
    };

    if let Err(e) = store.insert_entry(&entry) {
        error!("Failed to store image entry: {}", e);
    } else {
        let _ = store.enforce_max_entries(max_entries);
        info!(
            "Captured new image entry: [{}] ({} bytes)",
            mime_type, byte_size
        );
    }
}

// ---------------------------------------------------------------------------
// Clipboard read helpers (using xclip / wl-paste)
// ---------------------------------------------------------------------------

async fn get_clipboard_text(session: &str) -> Result<String> {
    let output = if session == "wayland" {
        tokio::process::Command::new("wl-paste")
            .arg("--no-newline")
            .arg("-t")
            .arg("text")
            .output()
            .await?
    } else {
        tokio::process::Command::new("xclip")
            .arg("-selection")
            .arg("clipboard")
            .arg("-o")
            .output()
            .await?
    };
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        anyhow::bail!("clipboard text read failed")
    }
}

async fn get_clipboard_html(session: &str) -> Result<String> {
    let output = if session == "wayland" {
        tokio::process::Command::new("wl-paste")
            .arg("--no-newline")
            .arg("-t")
            .arg("text/html")
            .output()
            .await?
    } else {
        tokio::process::Command::new("xclip")
            .arg("-selection")
            .arg("clipboard")
            .arg("-o")
            .arg("-t")
            .arg("text/html")
            .output()
            .await?
    };
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        anyhow::bail!("clipboard html read failed")
    }
}

async fn get_clipboard_image(session: &str) -> Result<Vec<u8>> {
    let output = if session == "wayland" {
        tokio::process::Command::new("wl-paste")
            .arg("--no-newline")
            .arg("-t")
            .arg("image/png")
            .output()
            .await?
    } else {
        tokio::process::Command::new("xclip")
            .arg("-selection")
            .arg("clipboard")
            .arg("-o")
            .arg("-t")
            .arg("image/png")
            .output()
            .await?
    };
    if output.status.success() && !output.stdout.is_empty() {
        Ok(output.stdout)
    } else {
        anyhow::bail!("clipboard image read failed")
    }
}
