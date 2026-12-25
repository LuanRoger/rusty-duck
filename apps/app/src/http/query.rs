use std::borrow::Cow;
use worker::{Response, Result};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum QueryError {
    Missing,
    Duplicate,
    Empty,
}

impl QueryError {
    pub(super) fn response(self) -> Result<Response> {
        let message = match self {
            Self::Missing => "Missing query parameter `q`",
            Self::Duplicate => "Duplicate query parameter `q`",
            Self::Empty => "Query parameter `q` must not be empty",
        };
        Response::error(message, 400)
    }
}

pub(super) fn query_param(url: &str) -> std::result::Result<Cow<'_, str>, QueryError> {
    let url = url.split('#').next().unwrap_or_default();
    let raw_query = url.split_once('?').map_or("", |(_, query)| query);
    let mut queries = form_urlencoded::parse(raw_query.as_bytes())
        .filter_map(|(key, value)| (key == "q").then_some(value));

    let query = queries.next().ok_or(QueryError::Missing)?;
    if queries.next().is_some() {
        return Err(QueryError::Duplicate);
    }
    if query.trim().is_empty() {
        return Err(QueryError::Empty);
    }
    Ok(query)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_query_without_trimming_or_normalizing() {
        assert_eq!(query_param("/suggest?other=1&q=%21git").unwrap(), "!git");
        assert_eq!(query_param("/suggest?q=%21yt+Rust+").unwrap(), "!yt Rust ");
    }

    #[test]
    fn requires_one_non_blank_query() {
        assert_eq!(query_param("/search"), Err(QueryError::Missing));
        assert_eq!(query_param("/suggest?q=+"), Err(QueryError::Empty));
        assert_eq!(query_param("/suggest?q=a&q=b"), Err(QueryError::Duplicate));
    }
}
