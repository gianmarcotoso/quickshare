use crate::libs::truncate_file_name::truncate_file_name;

const FALLBACK_NAME: &str = "file";
const MAX_NAME_BYTES: usize = 200;
const RESERVED_CHARACTERS: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

pub fn sanitize_file_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or_default();

    let cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_control() || RESERVED_CHARACTERS.contains(&c) {
                '_'
            } else {
                c
            }
        })
        .collect();

    let trimmed = cleaned.trim().trim_matches('.').trim();

    if trimmed.is_empty() {
        return FALLBACK_NAME.to_string();
    }

    truncate_file_name(trimmed, MAX_NAME_BYTES)
}
