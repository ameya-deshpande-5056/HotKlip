use anyhow::Result;
use config::Config;
use log::{error, info, warn};
use std::env;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tokio::sync::Mutex;

mod clipboard;
mod config;
mod dbus_service;
mod storage;

use storage::Storage;

fn print_help() {
    println!("HotKlip Daemon - Background Clipboard Manager");
    println!();
    println!("USAGE:");
    println!("    hotklip-daemon [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!("    --safe-mode       Run in diagnostic safe mode (D-Bus & logging active; no clipboard monitoring or DB writes)");
    println!(
        "    --no-clipboard    Disable clipboard monitoring tasks (D-Bus service remains active)"
    );
    println!("    --verbose, -v     Enable debug log level");
    println!("    --help, -h        Print this help message");
}

#[tokio::main]
async fn main() -> Result<()> {
    // Register crash panic hook with backtrace capture
    hotklip_common::logging::setup_panic_hook("daemon");

    let args: Vec<String> = env::args().collect();
    let mut config = Config::default();

    for arg in args.iter().skip(1) {
        match arg.as_str() {
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            "--verbose" | "-v" => {
                config.verbose = true;
            }
            "--safe-mode" => {
                config.safe_mode = true;
            }
            "--no-clipboard" => {
                config.no_clipboard = true;
            }
            other => {
                eprintln!("Unknown option: {}", other);
                print_help();
                std::process::exit(1);
            }
        }
    }

    // Initialize dual logging (stdout + ~/.local/share/hotklip/logs/daemon.log)
    hotklip_common::logging::init_logging("daemon", config.verbose);

    info!("HotKlip daemon starting...");
    if config.safe_mode {
        warn!("============================================================");
        warn!(" SAFE MODE ACTIVE");
        warn!(" D-Bus service & logging active.");
        warn!(" Clipboard monitoring, reads/writes, and DB cleanup are DISABLED.");
        warn!("============================================================");
    }

    // Logging owns the log directory; safe mode keeps all database work in memory.
    if !config.safe_mode && config.auto_cleanup {
        hotklip_common::paths::ensure_dirs()?;
    }

    let storage = if config.safe_mode {
        info!("Safe mode: using an in-memory database");
        Arc::new(Mutex::new(Storage::new_in_memory()?))
    } else {
        let storage = Storage::new()?;
        info!(
            "Database initialized at {:?}",
            hotklip_common::paths::db_path()
        );
        Arc::new(Mutex::new(storage))
    };

    // Clean up non-starred temporary entries from previous sessions (unless in safe mode)
    if !config.safe_mode {
        let mut store = storage.lock().await;
        match store.cleanup_temporary() {
            Ok(cleaned) => {
                if cleaned > 0 {
                    info!(
                        "Cleaned up {} temporary entries from previous session",
                        cleaned
                    );
                }
            }
            Err(e) => {
                error!("Failed to cleanup temporary entries: {}", e);
            }
        }
    }

    let session = hotklip_common::paths::session_type();
    info!("Session type detected: {}", session);
    let paused = Arc::new(AtomicBool::new(false));

    // Start D-Bus service task
    let dbus_storage = Arc::clone(&storage);
    let dbus_paused = Arc::clone(&paused);
    let dbus_handle = tokio::spawn(async move {
        if let Err(e) = dbus_service::run_dbus_service(dbus_storage, dbus_paused).await {
            error!("D-Bus service error: {}", e);
        }
    });

    // Start clipboard monitoring task if not disabled by safe mode or --no-clipboard
    let should_monitor = !config.safe_mode && !config.no_clipboard;
    let clip_handle = if should_monitor {
        let clip_storage = Arc::clone(&storage);
        let clip_paused = Arc::clone(&paused);
        tokio::spawn(async move {
            if let Err(e) = clipboard::monitor_clipboard(
                clip_storage,
                clip_paused,
                config.max_entries,
                config.max_blob_size_mb,
                config.poll_interval_ms,
            )
            .await
            {
                error!("Clipboard monitor error: {}", e);
            }
        })
    } else {
        info!("Clipboard monitoring task skipped as per configuration.");
        tokio::spawn(async move {
            // Keep dummy task alive
            loop {
                tokio::time::sleep(tokio::time::Duration::from_secs(3600)).await;
            }
        })
    };

    info!("HotKlip daemon is running successfully.");

    // Wait for shutdown signals
    tokio::select! {
        _ = dbus_handle => {
            error!("D-Bus service task exited unexpectedly.");
        }
        _ = clip_handle => {
            error!("Clipboard monitor task exited unexpectedly.");
        }
        _ = tokio::signal::ctrl_c() => {
            info!("Received Ctrl+C / shutdown signal. Terminating daemon cleanly...");
        }
    }

    info!("HotKlip daemon stopped.");
    Ok(())
}
