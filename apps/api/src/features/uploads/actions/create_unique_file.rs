use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
};

use tokio::fs::{File, OpenOptions};

use crate::{
    core::action_error::ActionError, features::uploads::constants::MAX_NAME_ATTEMPTS,
    libs::numbered_file_name::numbered_file_name,
};

pub async fn create_unique_file(
    directory: &Path,
    name: &str,
) -> Result<(String, PathBuf, File), ActionError> {
    for attempt in 0..MAX_NAME_ATTEMPTS {
        let candidate = numbered_file_name(name, attempt);
        let path = directory.join(&candidate);

        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .await
        {
            Ok(file) => return Ok((candidate, path, file)),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(ActionError::internal(error)),
        }
    }

    Err(ActionError::internal(format!(
        "too many files named {name}"
    )))
}
