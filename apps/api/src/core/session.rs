use chrono::{DateTime, Utc};
use rand::{RngCore, rngs::OsRng};

const TOKEN_BYTES: usize = 10;

pub struct Session {
    token: String,
    started_at: DateTime<Utc>,
    executable_sha256: String,
}

impl Session {
    pub fn new(executable_sha256: String) -> Self {
        let mut token = [0u8; TOKEN_BYTES];
        OsRng.fill_bytes(&mut token);

        Self {
            token: hex::encode(token),
            started_at: Utc::now(),
            executable_sha256,
        }
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn started_at(&self) -> DateTime<Utc> {
        self.started_at
    }

    pub fn executable_sha256(&self) -> &str {
        &self.executable_sha256
    }
}
