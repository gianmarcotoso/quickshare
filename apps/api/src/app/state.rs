use std::sync::Arc;

use crate::{
    core::{app_config::AppConfig, session::Session},
    features::uploads::open_batches::OpenBatches,
};

#[derive(Clone)]
pub struct AppState(Arc<Inner>);

struct Inner {
    config: AppConfig,
    session: Session,
    batches: OpenBatches,
}

impl AppState {
    pub fn new(config: AppConfig, session: Session) -> Self {
        Self(Arc::new(Inner {
            config,
            session,
            batches: OpenBatches::default(),
        }))
    }

    pub fn config(&self) -> &AppConfig {
        &self.0.config
    }

    pub fn session(&self) -> &Session {
        &self.0.session
    }

    pub fn batches(&self) -> &OpenBatches {
        &self.0.batches
    }
}
