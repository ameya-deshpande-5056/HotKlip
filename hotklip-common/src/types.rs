use serde::{Deserialize, Serialize};

/// The content type classification for a clipboard entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ContentType {
    Text,
    Html,
    Image,
    File,
    Audio,
    Video,
    Other,
}

impl ContentType {
    /// Classify a MIME type into a ContentType variant.
    pub fn from_mime(mime: &str) -> Self {
        let mime_lower = mime.to_lowercase();
        if mime_lower.contains("uri-list") || mime_lower.contains("file") {
            ContentType::File
        } else if mime_lower.starts_with("text/html") {
            ContentType::Html
        } else if mime_lower.starts_with("text/")
            || mime_lower == "utf8_string"
            || mime_lower == "string"
        {
            ContentType::Text
        } else if mime_lower.starts_with("image/") {
            ContentType::Image
        } else if mime_lower.starts_with("audio/") {
            ContentType::Audio
        } else if mime_lower.starts_with("video/") {
            ContentType::Video
        } else {
            ContentType::Other
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            ContentType::Text => "text",
            ContentType::Html => "html",
            ContentType::Image => "image",
            ContentType::File => "file",
            ContentType::Audio => "audio",
            ContentType::Video => "video",
            ContentType::Other => "other",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s {
            "text" => ContentType::Text,
            "html" => ContentType::Html,
            "image" => ContentType::Image,
            "file" => ContentType::File,
            "audio" => ContentType::Audio,
            "video" => ContentType::Video,
            _ => ContentType::Other,
        }
    }
}

/// A clipboard entry stored in the database.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardEntry {
    pub id: String,
    pub content_type: ContentType,
    pub mime_type: String,
    pub text_content: Option<String>,
    pub blob_path: Option<String>,
    pub preview_path: Option<String>,
    pub byte_size: u64,
    pub is_pinned: bool,
    pub is_temporary: bool,
    pub created_at: String,
    pub last_used_at: String,
    pub source_app: Option<String>,
}

impl ClipboardEntry {
    /// Return a short display preview (for UI list items).
    pub fn display_preview(&self) -> String {
        match &self.content_type {
            ContentType::Text | ContentType::Html => {
                if let Some(ref text) = self.text_content {
                    let trimmed = text.trim();
                    if trimmed.len() > 120 {
                        let preview: String = trimmed.chars().take(120).collect();
                        format!("{}…", preview)
                    } else {
                        trimmed.to_string()
                    }
                } else {
                    "[Empty text]".to_string()
                }
            }
            ContentType::Image => format!("[Image — {}]", self.mime_type),
            ContentType::File => {
                if let Some(ref text) = self.text_content {
                    let lines: Vec<&str> = text.lines().collect();
                    if lines.len() == 1 {
                        format!("[File: {}]", lines[0])
                    } else {
                        format!("[{} files]", lines.len())
                    }
                } else {
                    "[File]".to_string()
                }
            }
            ContentType::Audio => format!("[Audio — {}]", self.mime_type),
            ContentType::Video => format!("[Video — {}]", self.mime_type),
            ContentType::Other => format!("[{} data]", self.mime_type),
        }
    }
}

/// Status information about the running daemon.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonStatus {
    pub running: bool,
    pub paused: bool,
    pub entry_count: u64,
    pub session_type: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_content_type_from_mime() {
        assert_eq!(ContentType::from_mime("text/plain"), ContentType::Text);
        assert_eq!(ContentType::from_mime("text/html"), ContentType::Html);
        assert_eq!(ContentType::from_mime("image/png"), ContentType::Image);
        assert_eq!(ContentType::from_mime("image/jpeg"), ContentType::Image);
        assert_eq!(ContentType::from_mime("text/uri-list"), ContentType::File);
        assert_eq!(ContentType::from_mime("audio/mp3"), ContentType::Audio);
        assert_eq!(ContentType::from_mime("video/mp4"), ContentType::Video);
        assert_eq!(
            ContentType::from_mime("application/octet-stream"),
            ContentType::Other
        );
    }

    #[test]
    fn test_display_preview() {
        let entry = ClipboardEntry {
            id: "123".to_string(),
            content_type: ContentType::Text,
            mime_type: "text/plain".to_string(),
            text_content: Some("Hello World".to_string()),
            blob_path: None,
            preview_path: None,
            byte_size: 11,
            is_pinned: false,
            is_temporary: true,
            created_at: "2026-07-24T20:00:00Z".to_string(),
            last_used_at: "2026-07-24T20:00:00Z".to_string(),
            source_app: None,
        };
        assert_eq!(entry.display_preview(), "Hello World");
    }

    #[test]
    fn test_display_preview_handles_multibyte_text() {
        let entry = ClipboardEntry {
            id: "unicode".to_string(),
            content_type: ContentType::Text,
            mime_type: "text/plain".to_string(),
            text_content: Some(format!("{}💥tail", "a".repeat(120))),
            blob_path: None,
            preview_path: None,
            byte_size: 128,
            is_pinned: false,
            is_temporary: true,
            created_at: "2026-07-24T20:00:00Z".to_string(),
            last_used_at: "2026-07-24T20:00:00Z".to_string(),
            source_app: None,
        };

        assert_eq!(entry.display_preview(), format!("{}…", "a".repeat(120)));
    }
}
