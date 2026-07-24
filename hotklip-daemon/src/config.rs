/// Configuration for the daemon.
#[derive(Debug, Clone)]
pub struct Config {
    pub max_entries: u32,
    pub max_blob_size_mb: u32,
    pub poll_interval_ms: u64,
    pub auto_cleanup: bool,
    pub safe_mode: bool,
    pub no_clipboard: bool,
    pub verbose: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            max_entries: 500,
            max_blob_size_mb: 50,
            poll_interval_ms: 500,
            auto_cleanup: true,
            safe_mode: false,
            no_clipboard: false,
            verbose: false,
        }
    }
}
