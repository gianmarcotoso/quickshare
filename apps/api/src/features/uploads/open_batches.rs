use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard},
};

use crate::features::uploads::batch::Batch;

#[derive(Default)]
pub struct OpenBatches(Mutex<HashMap<String, Arc<Batch>>>);

impl OpenBatches {
    pub fn insert(&self, batch: Arc<Batch>) {
        self.lock().insert(batch.id().to_string(), batch);
    }

    pub fn get(&self, id: &str) -> Option<Arc<Batch>> {
        self.lock().get(id).cloned()
    }

    pub fn remove(&self, id: &str) -> Option<Arc<Batch>> {
        self.lock().remove(id)
    }

    pub fn drain(&self) -> Vec<Arc<Batch>> {
        self.lock().drain().map(|(_, batch)| batch).collect()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Arc<Batch>>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
