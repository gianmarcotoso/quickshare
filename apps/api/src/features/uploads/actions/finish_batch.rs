use chrono::Utc;

use crate::{
    core::action_error::ActionError,
    features::uploads::batch::Batch,
    libs::{format_bytes::format_bytes, log_timestamp::log_timestamp},
};

pub async fn finish_batch(batch: &Batch) -> Result<(), ActionError> {
    let Some(summary) = batch
        .close(|files, bytes| {
            format!(
                "[{}] batch closed: {files} files, {} ({bytes} bytes)\n",
                log_timestamp(Utc::now(), batch.time_zone()),
                format_bytes(bytes)
            )
        })
        .map_err(ActionError::internal)?
    else {
        return Ok(());
    };

    tracing::info!(
        folder = %batch.directory().display(),
        files = summary.files,
        size = %format_bytes(summary.bytes),
        log_sha256 = %summary.log_sha256,
        "batch closed"
    );

    Ok(())
}
