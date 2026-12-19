use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_SIZE: u64 = 1024 * 1024;
const MAX_LOG_AGE_SECS: u64 = 7 * 24 * 60 * 60;

pub struct Logger {
    path: PathBuf,
    oldest_timestamp: Option<u64>,
}

impl Logger {
    pub fn open(path: impl Into<PathBuf>) -> io::Result<Self> {
        let path = path.into();
        OpenOptions::new().create(true).append(true).open(&path)?;

        let mut logger = Self {
            path,
            oldest_timestamp: None,
        };
        logger.prune(unix_timestamp(SystemTime::now()))?;

        Ok(logger)
    }

    pub fn log(&mut self, message: &str) -> io::Result<()> {
        let timestamp = unix_timestamp(SystemTime::now());
        let mut file = OpenOptions::new().append(true).open(&self.path)?;
        writeln!(file, "{timestamp} {message}")?;

        if self.oldest_timestamp.is_none() {
            self.oldest_timestamp = Some(timestamp);
        }

        if self.should_prune(timestamp)? {
            self.prune(timestamp)?;
        }

        Ok(())
    }

    fn should_prune(&self, now: u64) -> io::Result<bool> {
        let is_expired = self
            .oldest_timestamp
            .is_some_and(|oldest| now.saturating_sub(oldest) >= MAX_LOG_AGE_SECS);
        let is_too_large = fs::metadata(&self.path)?.len() > MAX_LOG_SIZE;

        Ok(is_expired || is_too_large)
    }

    fn prune(&mut self, now: u64) -> io::Result<()> {
        let contents = fs::read_to_string(&self.path)?;
        let cutoff = now.saturating_sub(MAX_LOG_AGE_SECS);

        let recent: Vec<&str> = contents
            .lines()
            .filter(|line| line_timestamp(line).is_some_and(|ts| ts >= cutoff))
            .collect();

        let mut kept_size = 0usize;
        let mut keep_from = recent.len();
        for (index, line) in recent.iter().enumerate().rev() {
            let line_size = line.len() + 1;
            if kept_size + line_size > MAX_LOG_SIZE as usize {
                break;
            }
            kept_size += line_size;
            keep_from = index;
        }

        let kept = &recent[keep_from..];
        let mut output = kept.join("\n");
        if !kept.is_empty() {
            output.push('\n');
        }

        if output != contents {
            let temp_path = temp_path(&self.path);
            fs::write(&temp_path, &output)?;
            fs::rename(&temp_path, &self.path)?;
        }

        self.oldest_timestamp = kept.first().and_then(|line| line_timestamp(line));
        Ok(())
    }
}

fn line_timestamp(line: &str) -> Option<u64> {
    line.split_whitespace().next()?.parse().ok()
}

fn unix_timestamp(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn temp_path(path: &Path) -> PathBuf {
    let mut temp = path.as_os_str().to_owned();
    temp.push(".tmp");
    PathBuf::from(temp)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_log_path(name: &str) -> PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!(
            "systat-{}-{}-{}.log",
            std::process::id(),
            name,
            unix_timestamp(SystemTime::now())
        ));
        path
    }

    #[test]
    fn prunes_entries_older_than_one_week() {
        let path = test_log_path("age");
        let now = unix_timestamp(SystemTime::now());
        let old_timestamp = now.saturating_sub(MAX_LOG_AGE_SECS + 10);
        fs::write(&path, format!("{old_timestamp} old entry\n")).unwrap();

        let mut logger = Logger::open(&path).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "");

        logger.log("fresh entry").unwrap();
        let contents = fs::read_to_string(&path).unwrap();
        assert!(contents.ends_with(" fresh entry\n"));

        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn prunes_oldest_entries_when_size_limit_is_exceeded() {
        let path = test_log_path("size");
        let now = unix_timestamp(SystemTime::now());
        let filler = format!("{now} {}\n", "a".repeat(1020));
        let count = (MAX_LOG_SIZE as usize - 500) / filler.len();
        fs::write(&path, filler.repeat(count)).unwrap();

        let mut logger = Logger::open(&path).unwrap();
        assert!(fs::metadata(&path).unwrap().len() <= MAX_LOG_SIZE);

        let message = "b".repeat(1000);
        logger.log(&message).unwrap();

        assert!(fs::metadata(&path).unwrap().len() <= MAX_LOG_SIZE);
        assert!(fs::read_to_string(&path).unwrap().contains(&message));

        fs::remove_file(&path).unwrap();
    }
}
