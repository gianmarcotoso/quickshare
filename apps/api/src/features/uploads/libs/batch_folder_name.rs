use chrono::{DateTime, Utc};

use crate::features::uploads::constants::BATCH_FOLDER_FORMAT;

pub fn batch_folder_name(started_at: DateTime<Utc>, attempt: u32) -> String {
    let base = started_at.format(BATCH_FOLDER_FORMAT);

    if attempt == 0 {
        base.to_string()
    } else {
        format!("{base}_{}", attempt + 1)
    }
}
