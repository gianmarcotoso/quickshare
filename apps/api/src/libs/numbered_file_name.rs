pub fn numbered_file_name(name: &str, number: u32) -> String {
    if number == 0 {
        return name.to_string();
    }

    match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => format!("{stem} ({number}).{extension}"),
        _ => format!("{name} ({number})"),
    }
}
