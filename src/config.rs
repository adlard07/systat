use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

#[derive(Debug, Default)]
pub struct Config {
    pub write_logs: bool,
}

impl Config {
    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        let contents = match fs::read_to_string(path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(error),
        };

        Self::parse(&contents)
    }

    fn parse(contents: &str) -> io::Result<Self> {
        const CONFIG_SECTION: &str = "[package.metadata.SYSTATE]";

        let mut config = Self::default();
        let mut in_config_section = false;

        for (index, raw_line) in contents.lines().enumerate() {
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }

            if line.starts_with('[') && line.ends_with(']') {
                in_config_section = line == CONFIG_SECTION;
                continue;
            }

            if !in_config_section {
                continue;
            }

            let Some((key, value)) = line.split_once('=') else {
                return Err(invalid_config(index + 1, "expected key = value"));
            };

            match key.trim() {
                "write_logs" => {
                    config.write_logs = match value.trim() {
                        "true" => true,
                        "false" => false,
                        _ => {
                            return Err(invalid_config(
                                index + 1,
                                "write_logs must be true or false",
                            ));
                        }
                    };
                }
                unknown => {
                    return Err(invalid_config(
                        index + 1,
                        &format!("unknown setting '{unknown}'"),
                    ));
                }
            }
        }

        Ok(config)
    }
}

fn invalid_config(line: usize, message: &str) -> io::Error {
    io::Error::new(
        ErrorKind::InvalidData,
        format!("invalid config on line {line}: {message}"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = "\
[package]
name = \"demo\"

[package.metadata.SYSTATE]
write_logs = true
";

    #[test]
    fn defaults_to_disabled_logging() {
        let config = Config::parse("").unwrap();
        assert!(!config.write_logs);
    }

    #[test]
    fn parses_write_logs_from_manifest_section() {
        assert!(Config::parse(CONFIG).unwrap().write_logs);
        assert!(!Config::parse("write_logs = true").unwrap().write_logs);
    }

    #[test]
    fn rejects_invalid_values_in_config_section() {
        let invalid_value = "[package.metadata.SYSTATE]\nwrite_logs = yes";
        let unknown_key = "[package.metadata.SYSTATE]\nunknown = true";

        assert!(Config::parse(invalid_value).is_err());
        assert!(Config::parse(unknown_key).is_err());
    }
}
