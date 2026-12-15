//! CLI entry — glue between the workspace crates. Command modules live in
//! this crate (entry → commands → handlers → DB layering); infrastructure
//! (core, table engine, DB, config, command registry, MCP) is re-exported
//! below so the pre-split `crate::<module>` paths keep resolving.

pub use subtrack_commands::{commands, help, router};
pub use subtrack_config::config;
pub use subtrack_core::{
    ansi, crypto, date, domain, flush, formats, fx, i18n, json, logger, parser, price, prompt,
    safe_path, set_exit_code, ui, validation, xlsx,
};
pub use subtrack_db::db;
pub use subtrack_mcp::mcp;
pub use subtrack_ui::table;

mod analytics;
mod audit;
mod backup;
mod budget;
mod bulk;
mod calendar;
mod changes;
mod check;
mod cleanup;
mod cli;
mod compare;
mod config_wizard;
mod currency;
mod dedupe;
mod display;
mod expense;
mod export;
mod forecast;
mod history;
mod io;
mod list;
mod maintenance;
mod menu;
mod notify;
mod optimize;
mod payment;
mod profile;
mod prompts;
mod receipt;
mod report;
mod review;
mod search;
mod stats;
mod subs;
mod suggest;
mod suggest_parser;
mod summary;
mod tags;
mod templates;
mod timeline;
mod trial;
mod upcoming;
mod usage;

/// Remove plaintext backing files left by this run (port of the TS
/// `process.on("exit")` cleanup). Unlinking an open SQLite file is safe on
/// Unix; on platforms where it is not, the error is ignored.
fn cleanup_temp_files() {
    let dir = crypto::config_dir();
    let _ = std::fs::remove_file(dir.join(".subtrack.open.db"));
    crypto::cleanup_temp_files();
}

pub fn run(args: Vec<std::ffi::OsString>) -> i32 {
    // `panic = "abort"` skips destructors, so the normal cleanup at the end of
    // this function would leave `.subtrack.open.db` (the full plaintext DB)
    // behind after any panic. The hook still runs before abort, so remove the
    // plaintext files there while preserving the default panic message.
    static PANIC_CLEANUP: std::sync::Once = std::sync::Once::new();
    PANIC_CLEANUP.call_once(|| {
        let default_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            cleanup_temp_files();
            default_hook(info);
        }));
    });

    let mut args_utf8: Vec<String> = Vec::with_capacity(args.len());
    for arg in args {
        match arg.into_string() {
            Ok(s) => args_utf8.push(s),
            Err(os) => {
                // Silently dropping the argument would change the command
                // (for example, lose the path of `import`).
                logger::fail(&format!(
                    "Argument is not valid UTF-8: {}",
                    os.to_string_lossy()
                ));
                flush();
                return 1;
            }
        }
    }
    let code = cli::run(&args_utf8);
    let exit = logger::exit_code();
    cleanup_temp_files();
    flush();
    if exit != 0 { exit } else { code }
}
