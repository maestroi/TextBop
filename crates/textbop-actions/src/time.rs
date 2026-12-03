use chrono::{DateTime, TimeZone, Utc};
use textbop_core::{Action, ActionError, ActionOutput};

use super::SimpleAction;

pub fn actions() -> Vec<Box<dyn Action>> {
    vec![
        Box::new(SimpleAction::new(
            "unix-to-iso",
            "Unix to ISO8601",
            "Convert Unix seconds to ISO8601",
            "time",
            &["unix", "timestamp", "iso"],
            |input, _| {
                let secs: i64 = input
                    .trim()
                    .parse()
                    .map_err(|_| ActionError::new("invalid Unix timestamp"))?;
                let dt = Utc
                    .timestamp_opt(secs, 0)
                    .single()
                    .ok_or_else(|| ActionError::new("timestamp out of range"))?;
                Ok(ActionOutput::new(dt.to_rfc3339()))
            },
        )),
        Box::new(SimpleAction::new(
            "unix-ms-to-iso",
            "Unix ms to ISO8601",
            "Convert Unix milliseconds to ISO8601",
            "time",
            &["unix", "timestamp", "ms", "iso"],
            |input, _| {
                let ms: i64 = input
                    .trim()
                    .parse()
                    .map_err(|_| ActionError::new("invalid Unix millisecond timestamp"))?;
                let secs = ms.div_euclid(1000);
                let nanos = (ms.rem_euclid(1000)) * 1_000_000;
                let dt = Utc
                    .timestamp_opt(secs, nanos as u32)
                    .single()
                    .ok_or_else(|| ActionError::new("timestamp out of range"))?;
                Ok(ActionOutput::new(dt.to_rfc3339()))
            },
        )),
        Box::new(SimpleAction::new(
            "iso-to-unix",
            "ISO8601 to Unix",
            "Convert ISO8601 to Unix seconds",
            "time",
            &["unix", "timestamp", "iso"],
            |input, _| {
                let dt = DateTime::parse_from_rfc3339(input.trim())
                    .map_err(|_| ActionError::new("invalid ISO8601 timestamp"))?;
                Ok(ActionOutput::new(dt.timestamp().to_string()))
            },
        )),
        Box::new(SimpleAction::new(
            "current-timestamp",
            "Current UTC Timestamp",
            "Print current UTC time (ISO8601 and Unix)",
            "time",
            &["current", "now", "timestamp"],
            |_, _| {
                let now = Utc::now();
                Ok(ActionOutput::new(format!(
                    "{}\n{}",
                    now.to_rfc3339(),
                    now.timestamp()
                )))
            },
        )),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(id: &str, input: &str) -> Result<String, String> {
        let actions = actions();
        let a = actions.iter().find(|a| a.id() == id).unwrap();
        a.run(input, &serde_json::json!({}))
            .map(|o| o.text)
            .map_err(|e| e.message)
    }

    #[test]
    fn unix_iso_roundtrip() {
        let iso = run("unix-to-iso", "1700000000").unwrap();
        assert!(iso.starts_with("2023-11-14"));
        assert_eq!(run("iso-to-unix", &iso).unwrap(), "1700000000");
    }

    #[test]
    fn ms_conversion() {
        let iso = run("unix-ms-to-iso", "1700000000000").unwrap();
        assert!(iso.starts_with("2023-11-14"));
    }
}
