use crate::paths;
use std::fs::OpenOptions;
use std::io::Write;
use std::panic;
use std::backtrace::Backtrace;
use chrono::Utc;

/// Set up structured panic handling logging to crash.log
pub fn setup_panic_hook(app_name: &'static str) {
    panic::set_hook(Box::new(move |panic_info| {
        let now = Utc::now().to_rfc3339();
        let thread = std::thread::current();
        let thread_name = thread.name().unwrap_or("unnamed");

        let payload = if let Some(s) = panic_info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = panic_info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Unknown panic payload".to_string()
        };

        let location = panic_info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown location".to_string());

        let backtrace = Backtrace::force_capture();

        let crash_report = format!(
            "==================================================\n\
             CRASH REPORT - [{}]\n\
             Time: {}\n\
             App: {}\n\
             Thread: {}\n\
             Location: {}\n\
             Message: {}\n\
             Backtrace:\n{:?}\n\
             ==================================================\n\n",
            now, now, app_name, thread_name, location, payload, backtrace
        );

        eprintln!("{}", crash_report);

        if let Ok(_) = paths::ensure_dirs() {
            let crash_file_path = paths::logs_dir().join("crash.log");
            if let Ok(mut file) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&crash_file_path)
            {
                let _ = file.write_all(crash_report.as_bytes());
            }
        }
    }));
}

/// Initialize env_logger with dual output (stdout and log file)
pub fn init_logging(app_name: &str, verbose: bool) {
    let log_level = if verbose { "debug" } else { "info" };

    let _ = paths::ensure_dirs();
    let log_file_path = paths::logs_dir().join(format!("{}.log", app_name));

    let file_target = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_file_path)
        .ok();

    let mut builder = env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or(log_level),
    );

    builder.format_timestamp_secs();

    if let Some(file) = file_target {
        let target_box = Box::new(file);
        // env_logger pipe output to file and stdout using custom target if needed,
        // or write formatted output to both file & stdout
        let writer = MultiWriter::new(target_box);
        builder.target(env_logger::Target::Pipe(Box::new(writer)));
    }

    builder.init();
}

struct MultiWriter {
    file: Box<std::fs::File>,
}

impl MultiWriter {
    fn new(file: Box<std::fs::File>) -> Self {
        Self { file }
    }
}

impl Write for MultiWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let _ = std::io::stdout().write(buf);
        let _ = self.file.write(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        let _ = std::io::stdout().flush();
        let _ = self.file.flush();
        Ok(())
    }
}
