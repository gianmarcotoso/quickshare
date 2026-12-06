use std::{
    collections::HashSet,
    net::IpAddr,
    sync::{Mutex, MutexGuard},
};

#[derive(Default)]
pub struct PortalClients(Mutex<HashSet<IpAddr>>);

impl PortalClients {
    pub fn insert(&self, ip: IpAddr) {
        self.lock().insert(ip);
    }

    pub fn contains(&self, ip: &IpAddr) -> bool {
        self.lock().contains(ip)
    }

    fn lock(&self) -> MutexGuard<'_, HashSet<IpAddr>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
