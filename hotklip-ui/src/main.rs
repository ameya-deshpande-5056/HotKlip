use gtk::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;
use log::info;
use std::env;

mod icons;
mod window;

fn print_help() {
    println!("HotKlip — Clipboard Manager UI");
    println!();
    println!("USAGE:");
    println!("    hotklip [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!("    --show            Show/toggle the clipboard history popup (Single-instance)");
    println!("    --diagnose        Run system & daemon diagnostics report");
    println!("    --reset-config    Reset local HotKlip configuration (Does NOT touch system/dconf settings)");
    println!(
        "    --purge-data      Remove all local user history and data (~/.local/share/hotklip)"
    );
    println!("    --verbose, -v     Enable debug logging");
    println!("    --help, -h        Print this help message");
}

fn run_diagnose() {
    println!("════════════════════════════════════════════════════════════");
    println!("  HotKlip Diagnostic Report");
    println!("════════════════════════════════════════════════════════════");
    println!("Version:             0.1.0");
    println!(
        "Desktop Session:     {}",
        hotklip_common::paths::session_type()
    );
    println!(
        "Desktop Environment: {}",
        env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "Unknown".into())
    );
    println!(
        "Data Directory:      {:?}",
        hotklip_common::paths::data_dir()
    );
    println!(
        "Config Directory:    {:?}",
        hotklip_common::paths::config_dir()
    );
    println!(
        "Logs Directory:      {:?}",
        hotklip_common::paths::logs_dir()
    );
    println!(
        "Database Path:       {:?} (exists: {})",
        hotklip_common::paths::db_path(),
        hotklip_common::paths::db_path().exists()
    );

    print!("Daemon D-Bus Status: ");
    match zbus::blocking::Connection::session() {
        Ok(conn) => {
            match zbus::blocking::Proxy::new(
                &conn,
                hotklip_common::paths::DBUS_NAME,
                hotklip_common::paths::DBUS_PATH,
                "com.hotklip.Daemon",
            ) {
                Ok(proxy) => {
                    let res: Result<String, _> = proxy.call("GetStatus", &());
                    match res {
                        Ok(status_json) => {
                            println!("ACTIVE\nStatus JSON: {}", status_json);
                        }
                        Err(e) => println!("ACTIVE (D-Bus call error: {})", e),
                    }
                }
                Err(e) => println!("UNREGISTERED / INACTIVE ({})", e),
            }
        }
        Err(e) => println!("D-Bus SESSION ERROR ({})", e),
    }
    println!("════════════════════════════════════════════════════════════");
}

fn run_reset_config() {
    println!("Resetting HotKlip configuration...");
    let cfg_dir = hotklip_common::paths::config_dir();
    if cfg_dir.exists() {
        if let Err(e) = std::fs::remove_dir_all(&cfg_dir) {
            eprintln!("Failed to reset config directory {:?}: {}", cfg_dir, e);
        } else {
            println!("Configuration directory {:?} removed.", cfg_dir);
        }
    } else {
        println!("No config directory found at {:?}.", cfg_dir);
    }
    let _ = hotklip_common::paths::ensure_dirs();
    println!("Configuration reset complete. System settings/dconf were untouched.");
}

fn run_purge_data() {
    println!("Purging HotKlip user data and history...");
    let data_dir = hotklip_common::paths::data_dir();
    if data_dir.exists() {
        if let Err(e) = std::fs::remove_dir_all(&data_dir) {
            eprintln!("Failed to purge user data directory {:?}: {}", data_dir, e);
        } else {
            println!("User data directory {:?} purged successfully.", data_dir);
        }
    } else {
        println!("No user data directory found at {:?}.", data_dir);
    }
    println!("Purge complete.");
}

fn main() {
    // Setup panic crash handler
    hotklip_common::logging::setup_panic_hook("ui");

    let args: Vec<String> = env::args().collect();
    let mut verbose = false;

    // Check early diagnostic / utility CLI commands before starting GTK app loop
    for arg in args.iter().skip(1) {
        match arg.as_str() {
            "--help" | "-h" => {
                print_help();
                return;
            }
            "--diagnose" => {
                run_diagnose();
                return;
            }
            "--reset-config" => {
                run_reset_config();
                return;
            }
            "--purge-data" => {
                run_purge_data();
                return;
            }
            "--verbose" | "-v" => {
                verbose = true;
            }
            _ => {}
        }
    }

    // Initialize dual logging
    hotklip_common::logging::init_logging("ui", verbose);
    info!("HotKlip UI starting...");

    // Build GTK4/Adwaita Application with single-instance enforcement via D-Bus Application ID
    let app = adw::Application::builder()
        .application_id("com.hotklip.UI")
        .flags(gtk::gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();

    // Primary instance window creation handler
    app.connect_activate(|app| {
        if let Some(win) = app.active_window() {
            win.present();
            return;
        }
        let win = window::create_window(app);
        win.present();
    });

    // Single-instance command-line handler (called on primary instance when secondary invoked)
    app.connect_command_line(|app, _| {
        app.activate();
        if let Some(win) = app.active_window() {
            if !win.is_visible() {
                win.set_visible(true);
            }
            win.present();
        }
        0
    });

    app.connect_shutdown(|_| {
        info!("HotKlip UI shutting down.");
    });

    app.run_with_args(&args);
}
