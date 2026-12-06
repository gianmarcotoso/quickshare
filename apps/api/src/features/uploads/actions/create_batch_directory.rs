use std::{io::ErrorKind, path::PathBuf};

use chrono::{DateTime, Utc};

use crate::{
    app::state::AppState,
    core::action_error::ActionError,
    features::uploads::{constants::MAX_NAME_ATTEMPTS, libs::batch_folder_name::batch_folder_name},
};

pub async fn create_batch_directory(
    state: &AppState,
    started_at: DateTime<Utc>,
) -> Result<(String, PathBuf), ActionError> {
    let data_path = &state.config().data_path;

    tokio::fs::create_dir_all(data_path)
        .await
        .map_err(ActionError::internal)?;

    for attempt in 0..MAX_NAME_ATTEMPTS {
        let name = batch_folder_name(started_at, attempt);
        let directory = data_path.join(&name);

        match tokio::fs::create_dir(&directory).await {
            Ok(()) => return Ok((name, directory)),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(ActionError::internal(error)),
        }
    }

    Err(ActionError::internal(format!(
        "too many batches started at {started_at}"
    )))
}
