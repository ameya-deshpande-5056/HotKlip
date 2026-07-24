use std::path::PathBuf;

/// Application name used for directories and D-Bus.
pub const APP_NAME: &str = "hotklip";

/// D-Bus well-known name.
pub const DBUS_NAME: &str = "com.hotklip.Daemon";

/// D-Bus object path.
pub const DBUS_PATH: &str = "/com/hotklip/Daemon";

/// Get the base data directory: ~/.local/share/hotklip/
pub fn data_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("~/.local/share"))
        .join(APP_NAME)
}

/// Get the database file path.
pub fn db_path() -> PathBuf {
    data_dir().join("clipboard.db")
}

/// Get the cache directory root.
pub fn cache_dir() -> PathBuf {
    data_dir().join("cache")
}

/// Get the image cache directory.
pub fn image_cache_dir() -> PathBuf {
    cache_dir().join("images")
}

/// Get the video cache directory.
pub fn video_cache_dir() -> PathBuf {
    cache_dir().join("videos")
}

/// Get the audio cache directory.
pub fn audio_cache_dir() -> PathBuf {
    cache_dir().join("audio")
}

/// Get the preview/thumbnail directory.
pub fn preview_dir() -> PathBuf {
    cache_dir().join("previews")
}

/// Get the logs directory: ~/.local/share/hotklip/logs/
pub fn logs_dir() -> PathBuf {
    data_dir().join("logs")
}

/// Get the config directory: ~/.config/hotklip/
pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("~/.config"))
        .join(APP_NAME)
}

/// Ensure all data directories exist.
pub fn ensure_dirs() -> std::io::Result<()> {
    std::fs::create_dir_all(data_dir())?;
    std::fs::create_dir_all(logs_dir())?;
    std::fs::create_dir_all(config_dir())?;
    std::fs::create_dir_all(image_cache_dir())?;
    std::fs::create_dir_all(video_cache_dir())?;
    std::fs::create_dir_all(audio_cache_dir())?;
    std::fs::create_dir_all(preview_dir())?;
    Ok(())
}

/// Detect if we are running under Wayland or X11.
pub fn session_type() -> String {
    std::env::var("XDG_SESSION_TYPE")
        .unwrap_or_else(|_| {
            if std::env::var("WAYLAND_DISPLAY").is_ok() {
                "wayland".to_string()
            } else {
                "x11".to_string()
            }
        })
}

