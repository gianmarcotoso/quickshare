use std::path::{Path, PathBuf};

use chrono_tz::Tz;
use config::Config;

pub const DEFAULT_LOG_LEVEL: &str = "info";
pub const API_PATH: &str = "/api";

pub struct AppConfig {
    pub bind: String,
    pub port: u16,

    pub data_path: PathBuf,

    pub max_upload_bytes: Option<u64>,

    pub log_level: String,
    pub time_zone: Tz,

    pub captive_portal: bool,
}

impl AppConfig {
    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let settings = Config::builder()
            .add_source(
                config::File::from(path)
                    .format(config::FileFormat::Ini)
                    .required(false),
            )
            .build()?;

        let bind = settings
            .get_string("Server.Bind")
            .unwrap_or_else(|_| "127.0.0.1".to_string());

        let port = match settings.get_int("Server.Port") {
            Ok(port) => u16::try_from(port)
                .map_err(|_| format!("Server.Port must be between 0 and 65535, found {port}"))?,
            Err(_) => 3030,
        };

        let max_upload_bytes = match settings.get_int("Upload.MaxBytes") {
            Ok(0) | Err(_) => None,
            Ok(bytes) => Some(u64::try_from(bytes).map_err(|_| {
                format!("Upload.MaxBytes must be 0 or a positive number, found {bytes}")
            })?),
        };

        let data_path = settings
            .get_string("Storage.DataPath")
            .unwrap_or_else(|_| "./data".to_string());

        let log_level = settings
            .get_string("Log.Level")
            .unwrap_or_else(|_| DEFAULT_LOG_LEVEL.to_string());

        let time_zone = match settings.get_string("Log.TimeZone") {
            Ok(name) if !name.trim().is_empty() => name.trim().parse::<Tz>().map_err(|_| {
                format!("Log.TimeZone must be an IANA time zone such as Europe/Rome, found {name}")
            })?,
            _ => iana_time_zone::get_timezone()
                .ok()
                .and_then(|name| name.parse().ok())
                .unwrap_or(Tz::UTC),
        };

        Ok(Self {
            bind,
            port,

            data_path: PathBuf::from(data_path),

            max_upload_bytes,

            log_level,
            time_zone,

            captive_portal: false,
        })
    }

    pub fn template() -> &'static str {
        include_str!("../../config.ini.template")
    }
}
