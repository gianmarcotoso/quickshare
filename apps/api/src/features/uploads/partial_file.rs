use std::{path::PathBuf, sync::Arc};

use chrono::Utc;

use crate::{features::uploads::batch::Batch, libs::log_timestamp::log_timestamp};

pub struct PartialFile {
    batch: Arc<Batch>,
    path: PathBuf,
    original_name: String,
    kept: bool,
}

impl PartialFile {
    pub fn new(batch: Arc<Batch>, path: PathBuf, original_name: String) -> Self {
        Self {
            batch,
            path,
            original_name,
            kept: false,
        }
    }

    pub fn keep(mut self) {
        self.kept = true;
    }
}

impl Drop for PartialFile {
    fn drop(&mut self) {
        if self.kept {
            return;
        }

        let _ = std::fs::remove_file(&self.path);

        tracing::warn!(name = %self.original_name, batch = %self.batch.id(), "upload not completed, partial file deleted");

        let _ = self.batch.append(&format!(
            "[{}] upload not completed, partial file deleted: {}\n\n",
            log_timestamp(Utc::now(), self.batch.time_zone()),
            self.original_name
        ));
    }
}
