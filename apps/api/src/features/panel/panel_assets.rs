use std::sync::LazyLock;

use rust_embed::RustEmbed;

use crate::{
    core::version::VERSION,
    features::panel::{constants::INDEX, libs::inject_version::inject_version},
};

#[derive(RustEmbed)]
#[folder = "../web/dist"]
#[allow_missing = true]
pub struct PanelAssets;

static INDEX_HTML: LazyLock<Option<String>> = LazyLock::new(|| {
    PanelAssets::get(INDEX)
        .map(|file| inject_version(&String::from_utf8_lossy(&file.data), VERSION))
});

pub fn index_html() -> Option<&'static str> {
    INDEX_HTML.as_deref()
}
