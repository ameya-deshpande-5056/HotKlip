use anyhow::{Context, Result};
use hotklip_common::paths;
use hotklip_common::types::{ClipboardEntry, ContentType};
use log::{debug, info, warn};
use rusqlite::{params, Connection};
use std::path::PathBuf;

pub struct Storage {
    conn: Connection,
}

impl Storage {
    pub fn new() -> Result<Self> {
        let db_path = paths::db_path();
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(&db_path)
            .with_context(|| format!("Failed to open database at {:?}", db_path))?;
        Self::from_connection(conn)
    }

    pub fn new_in_memory() -> Result<Self> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(conn: Connection) -> Result<Self> {
        conn.execute_batch("PRAGMA journal_mode=WAL;")?;
        conn.execute_batch("PRAGMA foreign_keys=ON;")?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS clipboard_entries (
                id TEXT PRIMARY KEY,
                content_type TEXT NOT NULL,
                mime_type TEXT NOT NULL,
                text_content TEXT,
                blob_path TEXT,
                preview_path TEXT,
                byte_size INTEGER NOT NULL DEFAULT 0,
                is_pinned INTEGER NOT NULL DEFAULT 0,
                is_temporary INTEGER NOT NULL DEFAULT 1,
                created_at TEXT NOT NULL,
                last_used_at TEXT NOT NULL,
                source_app TEXT
            );
            CREATE INDEX IF NOT EXISTS idx_created_at ON clipboard_entries(created_at DESC);
            CREATE INDEX IF NOT EXISTS idx_pinned ON clipboard_entries(is_pinned);
            CREATE INDEX IF NOT EXISTS idx_content_type ON clipboard_entries(content_type);",
        )?;
        info!("Database schema ready.");
        Ok(Storage { conn })
    }

    pub fn insert_entry(&mut self, entry: &ClipboardEntry) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO clipboard_entries
             (id, content_type, mime_type, text_content, blob_path, preview_path,
              byte_size, is_pinned, is_temporary, created_at, last_used_at, source_app)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                entry.id,
                entry.content_type.as_str(),
                entry.mime_type,
                entry.text_content,
                entry.blob_path,
                entry.preview_path,
                entry.byte_size as i64,
                entry.is_pinned as i32,
                entry.is_temporary as i32,
                entry.created_at,
                entry.last_used_at,
                entry.source_app,
            ],
        )?;
        debug!("Inserted entry: {} ({})", entry.id, entry.mime_type);
        Ok(())
    }

    pub fn find_duplicate_text(&self, text: &str) -> Result<Option<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT id FROM clipboard_entries WHERE content_type IN ('text', 'html') AND text_content = ?1 LIMIT 1",
        )?;
        Ok(stmt
            .query_row(params![text], |row| row.get::<_, String>(0))
            .ok())
    }

    pub fn find_duplicate_blob(&self, mime_type: &str, byte_size: u64) -> Result<Option<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT id FROM clipboard_entries WHERE mime_type = ?1 AND byte_size = ?2 ORDER BY created_at DESC LIMIT 1",
        )?;
        Ok(stmt
            .query_row(params![mime_type, byte_size as i64], |row| {
                row.get::<_, String>(0)
            })
            .ok())
    }

    pub fn touch_entry(&mut self, id: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "UPDATE clipboard_entries SET last_used_at = ?1, created_at = ?1 WHERE id = ?2",
            params![now, id],
        )?;
        Ok(())
    }

    fn row_to_entry(row: &rusqlite::Row) -> rusqlite::Result<ClipboardEntry> {
        Ok(ClipboardEntry {
            id: row.get(0)?,
            content_type: ContentType::from_str_lossy(&row.get::<_, String>(1)?),
            mime_type: row.get(2)?,
            text_content: row.get(3)?,
            blob_path: row.get(4)?,
            preview_path: row.get(5)?,
            byte_size: row.get::<_, i64>(6)? as u64,
            is_pinned: row.get::<_, i32>(7)? != 0,
            is_temporary: row.get::<_, i32>(8)? != 0,
            created_at: row.get(9)?,
            last_used_at: row.get(10)?,
            source_app: row.get(11)?,
        })
    }

    const SELECT_COLS: &str = "id, content_type, mime_type, text_content, blob_path, preview_path, byte_size, is_pinned, is_temporary, created_at, last_used_at, source_app";

    pub fn get_history(&self, limit: u32, offset: u32) -> Result<Vec<ClipboardEntry>> {
        let sql = format!(
            "SELECT {} FROM clipboard_entries ORDER BY is_pinned DESC, created_at DESC LIMIT ?1 OFFSET ?2",
            Self::SELECT_COLS
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let entries = stmt
            .query_map(params![limit, offset], Self::row_to_entry)?
            .filter_map(|r| r.ok())
            .collect();
        Ok(entries)
    }

    pub fn search(&self, query: &str) -> Result<Vec<ClipboardEntry>> {
        let pattern = format!("%{}%", query);
        let sql = format!(
            "SELECT {} FROM clipboard_entries WHERE text_content LIKE ?1 OR mime_type LIKE ?1 ORDER BY is_pinned DESC, created_at DESC LIMIT 50",
            Self::SELECT_COLS
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let entries = stmt
            .query_map(params![pattern], Self::row_to_entry)?
            .filter_map(|r| r.ok())
            .collect();
        Ok(entries)
    }

    pub fn get_entry(&self, id: &str) -> Result<Option<ClipboardEntry>> {
        let sql = format!(
            "SELECT {} FROM clipboard_entries WHERE id = ?1",
            Self::SELECT_COLS
        );
        let mut stmt = self.conn.prepare(&sql)?;
        Ok(stmt.query_row(params![id], Self::row_to_entry).ok())
    }

    pub fn set_pinned(&mut self, id: &str, pinned: bool) -> Result<bool> {
        let is_temp = if pinned { 0 } else { 1 };
        let affected = self.conn.execute(
            "UPDATE clipboard_entries SET is_pinned = ?1, is_temporary = ?2 WHERE id = ?3",
            params![pinned as i32, is_temp, id],
        )?;
        Ok(affected > 0)
    }

    pub fn delete_entry(&mut self, id: &str) -> Result<bool> {
        if let Some(entry) = self.get_entry(id)? {
            Self::cleanup_files(&entry);
        }
        let affected = self
            .conn
            .execute("DELETE FROM clipboard_entries WHERE id = ?1", params![id])?;
        Ok(affected > 0)
    }

    pub fn clear_history(&mut self) -> Result<u64> {
        for entry in self.get_entries_where("is_pinned = 0")? {
            Self::cleanup_files(&entry);
        }
        let affected = self
            .conn
            .execute("DELETE FROM clipboard_entries WHERE is_pinned = 0", [])?;
        Ok(affected as u64)
    }

    pub fn cleanup_temporary(&mut self) -> Result<u64> {
        for entry in self.get_entries_where("is_temporary = 1")? {
            Self::cleanup_files(&entry);
        }
        let affected = self
            .conn
            .execute("DELETE FROM clipboard_entries WHERE is_temporary = 1", [])?;
        Ok(affected as u64)
    }

    pub fn entry_count(&self) -> Result<u64> {
        let count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM clipboard_entries", [], |row| {
                    row.get(0)
                })?;
        Ok(count as u64)
    }

    pub fn enforce_max_entries(&mut self, max_entries: u32) -> Result<u64> {
        let mut stmt = self.conn.prepare(
            "SELECT id FROM clipboard_entries
             WHERE is_pinned = 0 ORDER BY created_at DESC LIMIT -1 OFFSET ?1",
        )?;
        let ids: Vec<String> = stmt
            .query_map(params![max_entries], |row| row.get(0))?
            .filter_map(|row| row.ok())
            .collect();
        drop(stmt);

        let mut removed = 0;
        for id in ids {
            if self.delete_entry(&id)? {
                removed += 1;
            }
        }
        Ok(removed)
    }

    fn get_entries_where(&self, condition: &str) -> Result<Vec<ClipboardEntry>> {
        let sql = format!(
            "SELECT {} FROM clipboard_entries WHERE {}",
            Self::SELECT_COLS,
            condition
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let entries = stmt
            .query_map([], Self::row_to_entry)?
            .filter_map(|r| r.ok())
            .collect();
        Ok(entries)
    }

    fn cleanup_files(entry: &ClipboardEntry) {
        if let Some(ref p) = entry.blob_path {
            let _ = std::fs::remove_file(p);
        }
        if let Some(ref p) = entry.preview_path {
            let _ = std::fs::remove_file(p);
        }
    }

    pub fn store_blob(
        &self,
        id: &str,
        content_type: &ContentType,
        data: &[u8],
        extension: &str,
    ) -> Result<PathBuf> {
        let cache_subdir = match content_type {
            ContentType::Image => paths::image_cache_dir(),
            ContentType::Video => paths::video_cache_dir(),
            ContentType::Audio => paths::audio_cache_dir(),
            _ => paths::cache_dir(),
        };
        std::fs::create_dir_all(&cache_subdir)?;
        let filename = format!("{}.{}", id, extension);
        let path = cache_subdir.join(filename);
        std::fs::write(&path, data)?;
        debug!("Stored blob: {:?} ({} bytes)", path, data.len());
        Ok(path)
    }

    pub fn generate_preview(&self, id: &str, image_data: &[u8]) -> Result<Option<PathBuf>> {
        let preview_dir = paths::preview_dir();
        std::fs::create_dir_all(&preview_dir)?;
        let preview_path = preview_dir.join(format!("{}_thumb.png", id));
        match image::load_from_memory(image_data) {
            Ok(img) => {
                let thumbnail = img.thumbnail(200, 200);
                thumbnail.save(&preview_path)?;
                Ok(Some(preview_path))
            }
            Err(e) => {
                warn!("Failed to generate preview: {}", e);
                Ok(None)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_memory_storage() -> Storage {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE clipboard_entries (
                id TEXT PRIMARY KEY,
                content_type TEXT NOT NULL,
                mime_type TEXT NOT NULL,
                text_content TEXT,
                blob_path TEXT,
                preview_path TEXT,
                byte_size INTEGER NOT NULL DEFAULT 0,
                is_pinned INTEGER NOT NULL DEFAULT 0,
                is_temporary INTEGER NOT NULL DEFAULT 1,
                created_at TEXT NOT NULL,
                last_used_at TEXT NOT NULL,
                source_app TEXT
            );",
        )
        .unwrap();
        Storage { conn }
    }

    #[test]
    fn test_storage_crud() {
        let mut store = in_memory_storage();
        let entry = ClipboardEntry {
            id: "uuid-1".to_string(),
            content_type: ContentType::Text,
            mime_type: "text/plain".to_string(),
            text_content: Some("Test clipboard item".to_string()),
            blob_path: None,
            preview_path: None,
            byte_size: 19,
            is_pinned: false,
            is_temporary: true,
            created_at: "2026-07-24T20:00:00Z".to_string(),
            last_used_at: "2026-07-24T20:00:00Z".to_string(),
            source_app: None,
        };

        // Insert
        store.insert_entry(&entry).unwrap();
        assert_eq!(store.entry_count().unwrap(), 1);

        // Fetch
        let fetched = store.get_entry("uuid-1").unwrap().unwrap();
        assert_eq!(fetched.text_content.unwrap(), "Test clipboard item");

        // Search
        let results = store.search("clipboard").unwrap();
        assert_eq!(results.len(), 1);

        // Pin
        store.set_pinned("uuid-1", true).unwrap();
        let pinned_entry = store.get_entry("uuid-1").unwrap().unwrap();
        assert!(pinned_entry.is_pinned);
        assert!(!pinned_entry.is_temporary);

        // Delete
        store.delete_entry("uuid-1").unwrap();
        assert_eq!(store.entry_count().unwrap(), 0);
    }

    #[test]
    fn test_max_entries_preserves_pinned_items() {
        let mut store = in_memory_storage();
        for index in 0..3 {
            let entry = ClipboardEntry {
                id: format!("temporary-{}", index),
                content_type: ContentType::Text,
                mime_type: "text/plain".to_string(),
                text_content: Some(format!("entry {}", index)),
                blob_path: None,
                preview_path: None,
                byte_size: 7,
                is_pinned: false,
                is_temporary: true,
                created_at: format!("2026-07-24T20:0{}:00Z", index),
                last_used_at: format!("2026-07-24T20:0{}:00Z", index),
                source_app: None,
            };
            store.insert_entry(&entry).unwrap();
        }

        let pinned = store.get_entry("temporary-0").unwrap().unwrap();
        store.set_pinned(&pinned.id, true).unwrap();
        assert_eq!(store.enforce_max_entries(1).unwrap(), 1);
        assert_eq!(store.entry_count().unwrap(), 2);
        assert!(store.get_entry("temporary-0").unwrap().unwrap().is_pinned);
    }
}
