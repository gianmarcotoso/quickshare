use std::fmt::Write;

use woothee::parser::Parser;

const UNKNOWN: &str = "UNKNOWN";
const SEPARATOR: &str = " · ";

pub fn describe_device(user_agent: &str) -> String {
    let mut description = String::new();

    if let Some(result) = Parser::new().parse(user_agent) {
        let known = |value: &str| !value.is_empty() && value != UNKNOWN;
        let parts = [
            (result.category, ""),
            (result.os, result.os_version.as_ref()),
            (result.name, result.version),
        ];

        for (name, version) in parts.into_iter().filter(|(name, _)| known(name)) {
            if !description.is_empty() {
                description.push_str(SEPARATOR);
            }

            description.push_str(name);

            if known(version) {
                let _ = write!(description, " {version}");
            }
        }
    }

    if description.is_empty() {
        description.push_str("unknown");
    }

    description
}
