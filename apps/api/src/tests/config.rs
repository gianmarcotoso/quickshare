use std::path::Path;

use tempfile::TempDir;

use crate::core::app_config::AppConfig;

fn load(contents: &str) -> Result<AppConfig, String> {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("config.ini");
    std::fs::write(&path, contents).unwrap();

    AppConfig::load(&path).map_err(|error| error.to_string())
}

#[test]
fn a_missing_config_file_gives_the_defaults() {
    let config = AppConfig::load(Path::new("/nonexistent/config.ini")).unwrap();

    assert_eq!(config.bind, "127.0.0.1");
    assert_eq!(config.port, 3030);
    assert_eq!(config.max_upload_bytes, None);
}

#[test]
fn the_time_zone_is_read_by_its_iana_name() {
    assert_eq!(
        load("[Log]\nTimeZone = Europe/Rome\n").unwrap().time_zone,
        chrono_tz::Europe::Rome
    );
    assert!(
        load("[Log]\nTimeZone = Mars/Olympus\n")
            .err()
            .is_some_and(|error| error.contains("Log.TimeZone"))
    );
}

#[test]
fn values_out_of_range_are_rejected() {
    assert!(
        load("[Server]\nPort = 70000\n")
            .err()
            .is_some_and(|error| error.contains("Server.Port"))
    );
    assert!(
        load("[Upload]\nMaxBytes = -1\n")
            .err()
            .is_some_and(|error| error.contains("Upload.MaxBytes"))
    );
}

#[test]
fn a_zero_upload_limit_means_no_limit() {
    assert_eq!(
        load("[Upload]\nMaxBytes = 0\n").unwrap().max_upload_bytes,
        None
    );
    assert_eq!(
        load("[Upload]\nMaxBytes = 2048\n")
            .unwrap()
            .max_upload_bytes,
        Some(2048)
    );
}
