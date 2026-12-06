use chrono::{DateTime, Utc};
use chrono_tz::Tz;

pub fn log_timestamp(moment: DateTime<Utc>, time_zone: Tz) -> String {
    format!(
        "{} ({})",
        moment.format("%Y-%m-%dT%H:%M:%SZ"),
        moment
            .with_timezone(&time_zone)
            .format("%Y-%m-%d %H:%M:%S %:z")
    )
}
