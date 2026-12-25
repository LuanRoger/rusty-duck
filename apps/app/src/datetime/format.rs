use chrono::{DateTime, SecondsFormat, Timelike, Utc};

use super::{DateTimeFormat, DateTimeQuery, DateTimeSource};

pub(super) fn resolve(
    query: DateTimeQuery,
    now: impl FnOnce() -> Option<DateTime<Utc>>,
) -> Option<String> {
    let instant = match query.source {
        DateTimeSource::Instant(instant) => instant,
        DateTimeSource::Now => now()?,
        DateTimeSource::Today => {
            let date = now()?.date_naive();
            if query.format == DateTimeFormat::Iso {
                return Some(date.to_string());
            }
            date.and_hms_opt(0, 0, 0)?.and_utc()
        }
    };
    Some(match query.format {
        DateTimeFormat::Iso => instant.to_rfc3339_opts(SecondsFormat::Millis, true),
        DateTimeFormat::Unix => instant.timestamp().to_string(),
        DateTimeFormat::UnixMillis => instant.timestamp_millis().to_string(),
        DateTimeFormat::Utc => format!(
            "{:02}:{:02}:{:02} UTC",
            instant.hour(),
            instant.minute(),
            instant.second()
        ),
        DateTimeFormat::Rfc2822 => instant.to_rfc2822(),
    })
}
