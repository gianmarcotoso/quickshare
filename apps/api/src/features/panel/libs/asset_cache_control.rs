use crate::features::panel::constants::{IMMUTABLE_ASSETS, IMMUTABLE_CACHE, REVALIDATE_CACHE};

pub fn asset_cache_control(path: &str) -> &'static str {
    if path.starts_with(IMMUTABLE_ASSETS) {
        IMMUTABLE_CACHE
    } else {
        REVALIDATE_CACHE
    }
}
