mod format;
mod parser;

use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DateTimeFormat {
    Iso,
    Unix,
    UnixMillis,
    Utc,
    Rfc2822,
}

#[derive(Debug)]
enum DateTimeSource {
    Now,
    Today,
    Instant(DateTime<Utc>),
}

#[derive(Debug)]
struct DateTimeQuery {
    source: DateTimeSource,
    format: DateTimeFormat,
}

fn now() -> Option<DateTime<Utc>> {
    #[cfg(target_arch = "wasm32")]
    let millis = worker::js_sys::Date::now() as i64;
    #[cfg(not(target_arch = "wasm32"))]
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_millis() as i64;
    DateTime::from_timestamp_millis(millis)
}

pub(crate) fn evaluate(query: &str) -> Option<String> {
    format::resolve(parser::parse(query)?, now)
}
