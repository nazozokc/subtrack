//! Config loading — port of `packages/subtrack/src/config.ts`.
//! The config file is `config.json` in the DB directory (possibly encrypted
//! with the SUBCCFG magic header).

use std::sync::Mutex;
use std::sync::OnceLock;

mod keys;
mod theme;

pub use keys::{CONFIG_KEYS, display_value};
pub use theme::display_theme;

use keys::{is_known_key, mask_secret, parse_budgets, stringify};

#[derive(Clone, Debug)]
/// A named budget entry from `config.budgets` (port of resolveBudget).
pub struct BudgetEntry {
    pub name: String,
    pub amount: f64,
    pub currency: Option<String>,
    pub categories: Vec<String>,
    pub period: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Config {
    /// Output language for the shared UI (`en` or `ja`).
    pub language: String,
    /// Status-message verbosity (`quiet`, `normal` or `verbose`).
    pub log_level: String,
    pub theme: String,
    pub table_min_width: i64,
    pub list_show_notes: bool,
    pub list_show_method: bool,
    pub default_currency: String,
    pub monthly_budget: f64,
    pub yearly_budget: Option<f64>,
    /// Individual color overrides (empty string when unset).
    pub table_border_color: String,
    pub table_header_color: String,
    pub table_zebra_color: String,
    pub accent_color: String,
    pub table_zebra: String,
    /// Raw parsed config object (for `config list`/`get` display).
    pub raw: serde_json::Map<String, serde_json::Value>,
    pub notify_days: i64,
    pub notify_channels: Vec<String>,
    pub slack_webhook: Option<String>,
    pub webhook_url: Option<String>,
    pub date_format: String,
    pub budgets: Vec<BudgetEntry>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            language: "en".to_string(),
            log_level: "normal".to_string(),
            theme: "default".to_string(),
            table_min_width: 40,
            list_show_notes: false,
            list_show_method: false,
            default_currency: "USD".to_string(),
            monthly_budget: 0.0,
            yearly_budget: None,
            table_border_color: String::new(),
            table_header_color: String::new(),
            table_zebra_color: String::new(),
            accent_color: String::new(),
            table_zebra: String::new(),
            raw: serde_json::Map::new(),
            notify_days: 7,
            notify_channels: Vec::new(),
            slack_webhook: None,
            webhook_url: None,
            date_format: "iso".to_string(),
            budgets: Vec::new(),
        }
    }
}

// Cached per-process; config is read-only for the list/reads scope.
static CONFIG: OnceLock<Mutex<Config>> = OnceLock::new();

pub fn load_config() -> Config {
    CONFIG
        .get_or_init(|| Mutex::new(read_config()))
        .lock()
        .unwrap()
        .clone()
}

fn read_config() -> Config {
    let mut cfg = Config::default();
    // `DEFAULT_CONFIG` in config.ts carries these two non-nullable defaults, so
    // they are present in `raw` even before the file sets them (and are thereby
    // persisted on the next save).
    cfg.raw
        .insert("theme".into(), serde_json::Value::String("default".into()));
    cfg.raw.insert(
        "defaultCurrency".into(),
        serde_json::Value::String("USD".into()),
    );
    cfg.raw
        .insert("language".into(), serde_json::Value::String("en".into()));
    cfg.raw.insert(
        "logLevel".into(),
        serde_json::Value::String("normal".into()),
    );
    let path = subtrack_core::crypto::config_dir().join("config.json");
    let decrypted = match subtrack_core::crypto::decrypt_file_if_needed(&path) {
        Ok(d) => d,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return cfg,
        Err(e) => {
            subtrack_core::logger::warn(&format!(
                "Failed to read config.json ({}); using defaults. The file is left untouched.",
                e
            ));
            return cfg;
        }
    };
    let json = match serde_json::from_slice::<serde_json::Value>(&decrypted) {
        Ok(j) => j,
        Err(e) => {
            subtrack_core::logger::warn(&format!(
                "Failed to parse config.json ({}); using defaults. The file is left untouched.",
                e
            ));
            return cfg;
        }
    };
    let obj = json.as_object();
    let get = |k: &str| -> Option<&serde_json::Value> { obj?.get(k) };
    let get_str =
        |k: &str| -> Option<String> { get(k).and_then(|v| v.as_str()).map(|s| s.to_string()) };
    if let Some(v) = get_str("language")
        && (v == "en" || v == "ja")
    {
        cfg.language = v;
    }
    if let Some(v) = get_str("logLevel")
        && ["quiet", "normal", "verbose"].contains(&v.as_str())
    {
        cfg.log_level = v;
    }
    cfg.theme = get_str("theme").unwrap_or_else(|| cfg.theme.clone());
    cfg.default_currency = get_str("defaultCurrency").unwrap_or(cfg.default_currency);
    cfg.monthly_budget = get("monthlyBudget").and_then(|v| v.as_f64()).unwrap_or(0.0);
    cfg.yearly_budget = get("yearlyBudget").and_then(|v| v.as_f64());
    cfg.list_show_notes = get_str("listShowNotes").as_deref() == Some("on");
    cfg.list_show_method = get_str("listShowMethod").as_deref() == Some("on");
    if let Some(v) = get("tableMinWidth").and_then(|v| v.as_i64()) {
        cfg.table_min_width = v
    }
    cfg.table_border_color = get_str("tableBorderColor").unwrap_or_default();
    cfg.table_header_color = get_str("tableHeaderColor").unwrap_or_default();
    cfg.table_zebra_color = get_str("tableZebraColor").unwrap_or_default();
    cfg.accent_color = get_str("accentColor").unwrap_or_default();
    cfg.table_zebra = get_str("tableZebra").unwrap_or_default();
    cfg.notify_days = get("notifyDays").and_then(|v| v.as_i64()).unwrap_or(7);
    cfg.notify_channels = get("notifyChannels")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    cfg.slack_webhook = get_str("slackWebhook");
    cfg.webhook_url = get_str("webhookUrl");
    cfg.date_format = get_str("dateFormat").unwrap_or_else(|| "iso".to_string());
    if let Some(arr) = get("budgets").and_then(|v| v.as_array()) {
        for item in arr {
            let Some(entry) = item.as_object() else {
                continue;
            };
            let name = entry
                .get("name")
                .and_then(|n| n.as_str())
                .unwrap_or_default();
            if name.is_empty() {
                continue;
            }
            cfg.budgets.push(BudgetEntry {
                name: name.to_string(),
                amount: entry.get("amount").and_then(|a| a.as_f64()).unwrap_or(0.0),
                currency: entry
                    .get("currency")
                    .and_then(|c| c.as_str())
                    .map(|s| s.to_string()),
                categories: entry
                    .get("categories")
                    .and_then(|c| c.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str().map(|s| s.to_string()))
                            .collect()
                    })
                    .unwrap_or_default(),
                period: entry
                    .get("period")
                    .and_then(|p| p.as_str())
                    .map(|s| s.to_string()),
            });
        }
    }
    if let Some(o) = obj {
        for (k, v) in o {
            cfg.raw.insert(k.clone(), v.clone());
        }
    }
    // Keep `config list` in sync with the effective (validated) values.
    cfg.raw.insert(
        "language".into(),
        serde_json::Value::String(cfg.language.clone()),
    );
    cfg.raw.insert(
        "logLevel".into(),
        serde_json::Value::String(cfg.log_level.clone()),
    );
    cfg
}

/// Apply the display-related settings to the process-wide runtime. Called
/// once at CLI startup so every layer (including DB/MCP warnings and help
/// rendering) sees the same language and log level.
pub fn apply_runtime(cfg: &Config) {
    subtrack_core::i18n::set_language(&cfg.language);
    subtrack_core::logger::set_level_code(&cfg.log_level);
}

/// Re-read config.json and refresh both the process cache and the runtime
/// settings derived from it. The entry menu runs several commands in one
/// process, so a setting changed there must be visible to the next action.
pub fn reload_config() -> Config {
    let cfg = read_config();
    let slot = CONFIG.get_or_init(|| Mutex::new(cfg.clone()));
    *slot.lock().unwrap() = cfg.clone();
    apply_runtime(&cfg);
    cfg
}

pub fn handle_config_list() -> i32 {
    let cfg = load_config();
    for key in CONFIG_KEYS {
        subtrack_core::logger::log(&format!("{}: {}", key, display_value(key, &cfg)));
    }
    match cfg.raw.get("budgets").and_then(|v| v.as_array()) {
        Some(arr) if !arr.is_empty() => {
            for b in arr {
                let name = b.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let amount = b
                    .get("amount")
                    .map(stringify)
                    .unwrap_or_else(|| "0".to_string());
                let currency = b.get("currency").and_then(|v| v.as_str()).unwrap_or("");
                let period = b
                    .get("period")
                    .and_then(|v| v.as_str())
                    .unwrap_or("monthly");
                let cats = b
                    .get("categories")
                    .and_then(|v| v.as_array())
                    .filter(|a| !a.is_empty())
                    .map(|a| {
                        format!(
                            " (categories: {})",
                            a.iter()
                                .map(|v| v.as_str().unwrap_or("").to_string())
                                .collect::<Vec<_>>()
                                .join(", ")
                        )
                    })
                    .unwrap_or_default();
                subtrack_core::logger::log(&format!(
                    "budgets: {} = {} {}/{}{}",
                    name, amount, currency, period, cats
                ));
            }
        }
        _ => subtrack_core::logger::log("budgets: (not set)"),
    }
    0
}

/// Port of `handleConfigGet`.
pub fn handle_config_get(key: &str) -> i32 {
    if !is_known_key(key) {
        subtrack_core::logger::fail(&format!(
            "Unknown config key: \"{}\". Valid: {}",
            key,
            CONFIG_KEYS.join(", ")
        ));
        return 1;
    }
    let cfg = load_config();
    subtrack_core::logger::log(&format!("{}: {}", key, display_value(key, &cfg)));
    0
}

/// Validate `value` for `key` without changing any state.
///
/// Both `config set` and the interactive wizard use this, so the two paths
/// accept exactly the same values and report the same errors.
pub fn validate_value(key: &str, value: &str) -> Result<(), String> {
    prepare_value(key, value).map(|_| ())
}

/// Validate `value` and stage it into `raw`, ready for `save_config_mut`.
pub fn apply_value(
    key: &str,
    value: &str,
    raw: &mut serde_json::Map<String, serde_json::Value>,
) -> Result<(), String> {
    let prepared = prepare_value(key, value)?;
    raw.insert(key.to_string(), prepared);
    Ok(())
}

fn prepare_value(key: &str, value: &str) -> Result<serde_json::Value, String> {
    macro_rules! bad {
        ($msg:expr) => {{
            return Err($msg.to_string());
        }};
    }
    match key {
        "defaultCurrency" => {
            if !subtrack_core::validation::is_valid_currency(value) {
                bad!(format!("Invalid currency code: \"{}\"", value));
            }
            Ok(value.into())
        }
        "monthlyBudget" | "yearlyBudget" => match subtrack_core::validation::js_number(value) {
            Some(n) if n >= 0.0 && n.is_finite() => Ok(subtrack_core::json::num_value(n)),
            _ => bad!(format!("{} must be a non-negative number", key)),
        },
        "budgets" => parse_budgets(value).map(serde_json::Value::Array),
        "language" => {
            if value != "en" && value != "ja" {
                bad!("language must be 'en' or 'ja'");
            }
            Ok(value.into())
        }
        "logLevel" => {
            if !["quiet", "normal", "verbose"].contains(&value) {
                bad!("logLevel must be 'quiet', 'normal' or 'verbose'");
            }
            Ok(value.into())
        }
        "theme" => {
            const THEMES: [&str; 4] = ["default", "light", "high-contrast", "none"];
            if !THEMES.contains(&value) {
                bad!(format!("theme must be one of: {}", THEMES.join(", ")));
            }
            Ok(value.into())
        }
        "tableBorderColor" | "tableHeaderColor" | "tableZebraColor" | "accentColor" => {
            if !subtrack_core::ansi::is_color_name(value) {
                bad!(format!(
                    "\"{}\" must be a color name: black, red, green, yellow, blue, \
 magenta, cyan, white, gray, brightRed, brightGreen, brightYellow, brightBlue, \
 brightMagenta, brightCyan, brightWhite",
                    key
                ));
            }
            Ok(value.into())
        }
        "tableZebra" => {
            if value != "on" && value != "off" {
                bad!("tableZebra must be 'on' or 'off'");
            }
            Ok(value.into())
        }
        "listShowNotes" | "listShowMethod" => {
            if value != "on" && value != "off" {
                bad!(format!("\"{}\" must be 'on' or 'off'", key));
            }
            Ok(value.into())
        }
        "tableMinWidth" => match subtrack_core::validation::js_number(value) {
            Some(n) if (20.0..=200.0).contains(&n) && n.fract() == 0.0 => {
                Ok(subtrack_core::json::num_value(n))
            }
            _ => bad!("tableMinWidth must be an integer between 20 and 200"),
        },
        "dateFormat" => {
            if value != "iso" && value != "short" {
                bad!("dateFormat must be 'iso' or 'short'");
            }
            Ok(value.into())
        }
        "notifyDays" => match subtrack_core::validation::js_number(value) {
            Some(n) if n >= 0.0 && n.fract() == 0.0 => Ok(subtrack_core::json::num_value(n)),
            _ => bad!("notifyDays must be a non-negative integer"),
        },
        "notifyChannels" => {
            let channels: Vec<String> = value
                .split(',')
                .map(|c| c.trim().to_lowercase())
                .filter(|c| !c.is_empty())
                .collect();
            if channels.is_empty()
                || channels
                    .iter()
                    .any(|c| !["os", "slack", "webhook"].contains(&c.as_str()))
            {
                bad!("notifyChannels must be a comma-separated list of: os, slack, webhook");
            }
            Ok(serde_json::Value::Array(
                channels.into_iter().map(|c| c.into()).collect(),
            ))
        }
        "slackWebhook" | "webhookUrl" => {
            if !value.starts_with("https://") {
                bad!(format!("{} must be an https:// URL", key));
            }
            Ok(value.into())
        }
        _ => bad!(format!(
            "Unknown config key: \"{}\". Valid: {}",
            key,
            CONFIG_KEYS.join(", ")
        )),
    }
}

/// Port of `handleConfigSet`. Returns 0 on success (config saved), 1 on the
/// first validation failure.
pub fn handle_config_set(key: &str, value: &str) -> i32 {
    let cfg = load_config();
    let mut raw = cfg.raw.clone();
    if let Err(error) = apply_value(key, value, &mut raw) {
        subtrack_core::logger::fail(&error);
        return 1;
    }
    if let Err(e) = save_config_raw(&raw) {
        subtrack_core::logger::fail(&format!("Failed to save config: {}", e));
        return 1;
    }
    reload_config();
    let display = if key == "slackWebhook" || key == "webhookUrl" {
        mask_secret(value)
    } else {
        value.to_string()
    };
    if let Ok(conn) = subtrack_db::db::open_db()
        && let Err(e) = subtrack_db::db::add_audit_log(
            &conn,
            "config.set",
            None,
            None,
            Some(&format!("{} = {}", key, display)),
            true,
        )
    {
        subtrack_core::logger::warn(&format!("Failed to write audit log entry: {}", e));
    }
    subtrack_core::logger::success(&format!("Set {} = {}", key, display));
    0
}

/// Write the config JSON back to disk (encrypted when a key is available).
/// Mutate the on-disk config object and persist it.
pub fn save_config_mut(
    f: impl FnOnce(&mut serde_json::Map<String, serde_json::Value>),
) -> std::io::Result<()> {
    let mut raw = load_config().raw;
    f(&mut raw);
    save_config_raw(&raw)?;
    reload_config();
    Ok(())
}

fn save_config_raw(raw: &serde_json::Map<String, serde_json::Value>) -> std::io::Result<()> {
    let dir = subtrack_core::crypto::config_dir_checked()?;
    subtrack_core::crypto::ensure_private_dir(&dir)?;
    let json = format!(
        "{}\n",
        serde_json::to_string_pretty(&serde_json::Value::Object(raw.clone()))
            .map_err(|e| std::io::Error::other(e.to_string()))?
    );
    // Always encrypt, mirroring `save_db`: the DB is always encrypted and the
    // captured config carries the SUBCCFG header. Writing plaintext here (when
    // no key exists yet) produced a file that `decrypt_file_if_needed` then
    // misdetected as an encrypted database, silently discarding the config.
    let key = subtrack_core::crypto::get_or_create_key()?;
    let mut bytes = subtrack_core::crypto::CONFIG_MAGIC.to_vec();
    bytes.extend(subtrack_core::crypto::encrypt_buffer(&key, json.as_bytes()));
    let path = dir.join("config.json");
    // Never overwrite a config we could not read: a transient key/passphrase
    // problem would otherwise replace the real config with defaults.
    if path.exists()
        && let Err(e) = subtrack_core::crypto::decrypt_file_if_needed(&path)
    {
        return Err(std::io::Error::other(format!(
            "Refusing to overwrite unreadable config.json ({}). Fix the encryption key or passphrase first.",
            e
        )));
    }
    subtrack_core::crypto::write_secret_file_atomic(&path, &bytes)
}

/// Re-encrypt `config.json` with the active (latest) key. Returns `true` when a
/// rewrite happened. The caller must switch the KDF marker first.
pub fn rekey_config_to_latest() -> std::io::Result<bool> {
    let dir = subtrack_core::crypto::config_dir_checked()?;
    let path = dir.join("config.json");
    let Ok(raw) = std::fs::read(&path) else {
        return Ok(false);
    };
    if raw.len() < subtrack_core::crypto::CONFIG_MAGIC.len()
        || !raw.starts_with(subtrack_core::crypto::CONFIG_MAGIC)
    {
        return Ok(false);
    }
    let ciphertext = &raw[subtrack_core::crypto::CONFIG_MAGIC.len()..];
    let Some(encrypted) = subtrack_core::crypto::rekey_ciphertext(ciphertext)? else {
        return Ok(false);
    };
    let mut bytes = subtrack_core::crypto::CONFIG_MAGIC.to_vec();
    bytes.extend(encrypted);
    subtrack_core::crypto::write_secret_file_atomic(&path, &bytes)?;
    Ok(true)
}

/// Port of `handleConfigReset`.
pub fn handle_config_reset() -> i32 {
    let dir = subtrack_core::crypto::config_dir();
    for name in ["config.json", "config.json.sha256"] {
        match std::fs::remove_file(dir.join(name)) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                subtrack_core::logger::fail(&format!("Failed to remove {}: {}", name, e));
                return 1;
            }
        }
    }
    reload_config();
    subtrack_core::logger::success("Config reset to defaults");
    0
}
