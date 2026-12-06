use crate::features::panel::constants::VERSION_META;

pub fn inject_version(html: &str, version: &str) -> String {
    html.replacen(
        "<head>",
        &format!(r#"<head><meta name="{VERSION_META}" content="{version}" />"#),
        1,
    )
}
