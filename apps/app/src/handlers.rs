use std::borrow::Cow;

use worker::{Request, Response, Result};

use crate::bang::suggest_bangs;
use crate::resolver::{URLResult, mount_url, parse};

#[derive(Debug, PartialEq, Eq)]
enum QueryError {
    Missing,
    Duplicate,
    Empty,
}

pub fn query(req: &Request) -> Result<Response> {
    with_query(req, |query| match mount_url(parse(query)) {
        URLResult::Redirect(url) => Ok(Response::builder()
            .with_status(307)
            .with_header("Location", &url)?
            .empty()),
        URLResult::NotFound => Response::error("No search destination found for this query", 404),
    })
}

pub fn suggest(req: &Request) -> Result<Response> {
    let mut response = with_query(req, |query| {
        let mut response = Response::from_json(&(query, suggest_bangs(query)))?;
        response
            .headers_mut()
            .set("Content-Type", "application/x-suggestions+json")?;
        Ok(response)
    })?;
    response.headers_mut().set("Cache-Control", "no-store")?;
    Ok(response)
}

fn with_query(req: &Request, handler: impl FnOnce(&str) -> Result<Response>) -> Result<Response> {
    match query_param(&req.inner().url()) {
        Ok(query) => handler(&query),
        Err(QueryError::Missing) => Response::error("Missing query parameter `q`", 400),
        Err(QueryError::Duplicate) => Response::error("Duplicate query parameter `q`", 400),
        Err(QueryError::Empty) => Response::error("Query parameter `q` must not be empty", 400),
    }
}

fn query_param(url: &str) -> std::result::Result<Cow<'_, str>, QueryError> {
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

pub fn health() -> Result<Response> {
    Ok(Response::builder()
        .with_header("Content-Type", "application/json")?
        .fixed(br#"{"message":"OK"}"#.to_vec()))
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
