use anyhow::Result;
use hotklip_common::paths;
use hotklip_common::types::DaemonStatus;
use log::{error, info};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::Mutex;
use zbus::{interface, Connection};

use crate::storage::Storage;

/// D-Bus service object that exposes the clipboard daemon's functionality.
pub struct DaemonService {
    storage: Arc<Mutex<Storage>>,
    paused: Arc<AtomicBool>,
}

#[interface(name = "com.hotklip.Daemon")]
impl DaemonService {
    /// Get clipboard history as JSON array.
    async fn get_history(&self, limit: u32, offset: u32) -> String {
        let store = self.storage.lock().await;
        match store.get_history(limit, offset) {
            Ok(entries) => serde_json::to_string(&entries).unwrap_or_else(|_| "[]".to_string()),
            Err(e) => {
                error!("get_history error: {}", e);
                "[]".to_string()
            }
        }
    }

    /// Search clipboard entries, returns JSON array.
    async fn search(&self, query: String) -> String {
        let store = self.storage.lock().await;
        match store.search(&query) {
            Ok(entries) => serde_json::to_string(&entries).unwrap_or_else(|_| "[]".to_string()),
            Err(e) => {
                error!("search error: {}", e);
                "[]".to_string()
            }
        }
    }

    /// Pin an entry by ID.
    async fn pin_entry(&self, id: String) -> bool {
        let mut store = self.storage.lock().await;
        store.set_pinned(&id, true).unwrap_or(false)
    }

    /// Unpin an entry by ID.
    async fn unpin_entry(&self, id: String) -> bool {
        let mut store = self.storage.lock().await;
        store.set_pinned(&id, false).unwrap_or(false)
    }

    /// Delete an entry by ID.
    async fn delete_entry(&self, id: String) -> bool {
        let mut store = self.storage.lock().await;
        store.delete_entry(&id).unwrap_or(false)
    }

    /// Clear all non-starred history.
    async fn clear_history(&self) -> u64 {
        let mut store = self.storage.lock().await;
        store.clear_history().unwrap_or(0)
    }

    /// Get the text or file path content for an entry (for pasting).
    async fn get_entry_content(&self, id: String) -> String {
        let store = self.storage.lock().await;
        match store.get_entry(&id) {
            Ok(Some(entry)) => {
                if let Some(text) = entry.text_content {
                    text
                } else if let Some(blob_path) = entry.blob_path {
                    blob_path
                } else {
                    String::new()
                }
            }
            _ => String::new(),
        }
    }

    /// Get entry blob path (for images).
    async fn get_entry_blob_path(&self, id: String) -> String {
        let store = self.storage.lock().await;
        match store.get_entry(&id) {
            Ok(Some(entry)) => entry.blob_path.unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// Get entry preview path.
    async fn get_entry_preview_path(&self, id: String) -> String {
        let store = self.storage.lock().await;
        match store.get_entry(&id) {
            Ok(Some(entry)) => entry.preview_path.unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// Pause or resume clipboard monitoring.
    async fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
        info!(
            "Clipboard monitoring {}",
            if paused { "paused" } else { "resumed" }
        );
    }

    /// Get daemon status as JSON.
    async fn get_status(&self) -> String {
        let store = self.storage.lock().await;
        let paused = self.paused.load(Ordering::Relaxed);
        let status = DaemonStatus {
            running: true,
            paused,
            entry_count: store.entry_count().unwrap_or(0),
            session_type: paths::session_type(),
        };
        serde_json::to_string(&status).unwrap_or_else(|_| "{}".to_string())
    }
}

/// Start the D-Bus service and run forever.
pub async fn run_dbus_service(storage: Arc<Mutex<Storage>>, paused: Arc<AtomicBool>) -> Result<()> {
    let service = DaemonService { storage, paused };

    let conn = Connection::session().await?;

    conn.object_server().at(paths::DBUS_PATH, service).await?;

    conn.request_name(paths::DBUS_NAME).await?;

    info!(
        "D-Bus service registered at {} on {}",
        paths::DBUS_PATH,
        paths::DBUS_NAME
    );

    // Keep running forever
    loop {
        tokio::time::sleep(tokio::time::Duration::from_secs(3600)).await;
    }
}
