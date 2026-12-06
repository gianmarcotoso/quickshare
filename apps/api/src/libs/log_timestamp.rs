use chrono::{DateTime, Local, Utc};

pub fn log_timestamp(moment: DateTime<Utc>) -> String {
    format!(
        "{} ({})",
        moment.format("%Y-%m-%dT%H:%M:%SZ"),
        moment.with_timezone(&Local).format("%Y-%m-%d %H:%M:%S %:z")
    )
}
