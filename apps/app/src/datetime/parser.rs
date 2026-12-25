use chrono::{DateTime, Datelike};

use super::{DateTimeFormat, DateTimeQuery, DateTimeSource};

const UNIX_DIGITS: usize = 10;
const UNIX_MILLIS_DIGITS: usize = 13;
const UNIX_ALIASES: &[&str] = &["unix", "epoch", "timestamp"];

impl DateTimeFormat {
    fn parse(name: &str, suffix: Option<&str>) -> Option<Self> {
        if UNIX_ALIASES
            .iter()
            .any(|alias| name.eq_ignore_ascii_case(alias))
        {
            return match suffix {
                None => Some(Self::Unix),
                Some(unit) if unit.eq_ignore_ascii_case("ms") => Some(Self::UnixMillis),
                _ => None,
            };
        }

        match suffix {
            None if name.eq_ignore_ascii_case("iso") || name.eq_ignore_ascii_case("iso8601") => {
                Some(Self::Iso)
            }
            Some("8601") if name.eq_ignore_ascii_case("iso") => Some(Self::Iso),
            None if name.eq_ignore_ascii_case("utc") => Some(Self::Utc),
            None if name.eq_ignore_ascii_case("rfc2822") => Some(Self::Rfc2822),
            Some("2822") if name.eq_ignore_ascii_case("rfc") => Some(Self::Rfc2822),
            _ => None,
        }
    }
}

impl DateTimeSource {
    fn parse(source: &str) -> Option<Self> {
        if source.eq_ignore_ascii_case("now") {
            return Some(Self::Now);
        }
        if source.eq_ignore_ascii_case("today") {
            return Some(Self::Today);
        }
        let instant = if source.bytes().all(|b| b.is_ascii_digit()) {
            match source.len() {
                UNIX_DIGITS => DateTime::from_timestamp(source.parse().ok()?, 0)?,
                UNIX_MILLIS_DIGITS => DateTime::from_timestamp_millis(source.parse().ok()?)?,
                _ => return None,
            }
        } else {
            DateTime::parse_from_rfc3339(source).ok()?.to_utc()
        };
        (0..=9999)
            .contains(&instant.year())
            .then_some(Self::Instant(instant))
    }
}

pub(super) fn parse(query: &str) -> Option<DateTimeQuery> {
    let query = query.trim_start();
    if !matches!(
        query.as_bytes().first()?,
        b'0'..=b'9' | b'n' | b'N' | b't' | b'T'
    ) {
        return None;
    }
    let mut words = query.split_whitespace();
    let source = words.next()?;
    let operator = words.next()?;
    if !operator.eq_ignore_ascii_case("in") && !operator.eq_ignore_ascii_case("to") {
        return None;
    }
    let format = DateTimeFormat::parse(words.next()?, words.next())?;
    if words.next().is_some() {
        return None;
    }
    Some(DateTimeQuery {
        source: DateTimeSource::parse(source)?,
        format,
    })
}

#[cfg(test)]
mod tests {
    use super::super::format::resolve;
    use super::*;

    const FIXED_MILLIS: i64 = 1_797_795_025_123;
    const ISO: &str = "2026-12-20T19:30:25.123Z";

    #[test]
    fn formats_current_utc_time_and_date() {
        for (input, expected) in [
            ("now in iso", ISO),
            ("NOW IN ISO", ISO),
            ("  now  in  iso  8601 ", ISO),
            ("now to ISO8601", ISO),
            ("today in iso", "2026-12-20"),
            ("today to utc", "00:00:00 UTC"),
            ("now in utc", "19:30:25 UTC"),
            ("now in unix", "1797795025"),
            ("now in epoch", "1797795025"),
            ("now to timestamp", "1797795025"),
            ("now in unix ms", "1797795025123"),
            ("now in EPOCH MS", "1797795025123"),
            ("now to timestamp ms", "1797795025123"),
            ("now in rfc2822", "Sun, 20 Dec 2026 19:30:25 +0000"),
            ("now to RFC 2822", "Sun, 20 Dec 2026 19:30:25 +0000"),
        ] {
            let result = resolve(parse(input).unwrap(), || {
                DateTime::from_timestamp_millis(FIXED_MILLIS)
            });
            assert_eq!(result.as_deref(), Some(expected), "{input}");
        }
    }

    #[test]
    fn converts_fixed_instants_without_reading_the_clock() {
        for (input, expected) in [
            ("1797795025 to iso", "2026-12-20T19:30:25.000Z"),
            ("1797795025123 to iso", ISO),
            ("2026-12-20T19:30:25Z to unix", "1797795025"),
            ("2026-12-20T19:30:25Z to unix ms", "1797795025000"),
            ("2026-12-20T16:30:25.123-03:00 to iso", ISO),
            ("2026-12-20t19:30:25.123z to epoch ms", "1797795025123"),
        ] {
            let result = resolve(parse(input).unwrap(), || panic!("unexpected clock access"));
            assert_eq!(result.as_deref(), Some(expected), "{input}");
        }
    }

    #[test]
    fn rejects_invalid_or_partial_input() {
        for input in [
            "2026-02-30T00:00:00Z to unix",
            "now in unknown",
            "now in iso extra",
            "now in unix ms extra",
            "today to",
            "2026",
            "2026 to iso",
            "12345678901 to iso",
            "123456789012 to iso",
            "12345678901234 to iso",
            "what is unix timestamp",
            "unix timestamp documentation",
            "!g now in iso",
            ":uuid",
            "1+1",
            "100 km to miles",
        ] {
            assert!(parse(input).is_none(), "{input}");
        }
    }
}
