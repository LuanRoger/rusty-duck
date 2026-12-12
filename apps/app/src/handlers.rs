use worker::{Request, Response, Result};

use crate::resolver::{URLResult, mount_url, parse};

#[derive(Debug, PartialEq, Eq)]
enum SearchError {
    MissingQuery,
    DuplicateQuery,
    EmptyQuery,
    NotFound,
}

pub fn query(req: &Request) -> Result<Response> {
    match resolve_search(&req.inner().url()) {
        Ok(url) => Ok(Response::builder()
            .with_status(307)
            .with_header("Location", &url)?
            .empty()),
        Err(SearchError::MissingQuery) => Response::error("Missing query parameter `q`", 400),
        Err(SearchError::DuplicateQuery) => Response::error("Duplicate query parameter `q`", 400),
        Err(SearchError::EmptyQuery) => {
            Response::error("Query parameter `q` must not be empty", 400)
        }
        Err(SearchError::NotFound) => {
            Response::error("No search destination found for this query", 404)
        }
    }
}

fn resolve_search(url: &str) -> std::result::Result<String, SearchError> {
    let url = url.split('#').next().unwrap_or_default();
    let raw_query = url.split_once('?').map_or("", |(_, query)| query);
    let mut queries = form_urlencoded::parse(raw_query.as_bytes())
        .filter_map(|(key, value)| (key == "q").then_some(value));

    let query = queries.next().ok_or(SearchError::MissingQuery)?;
    if queries.next().is_some() {
        return Err(SearchError::DuplicateQuery);
    }
    if query.trim().is_empty() {
        return Err(SearchError::EmptyQuery);
    }

    match mount_url(parse(&query)) {
        URLResult::Redirect(url) => Ok(url),
        URLResult::NotFound => Err(SearchError::NotFound),
    }
}

pub fn health() -> Result<Response> {
    Ok(Response::builder()
        .with_header("Content-Type", "application/json")?
        .fixed(br#"{"message":"OK"}"#.to_vec()))
}

#[cfg(test)]
mod tests {
    use super::{SearchError, resolve_search};

    #[test]
    fn validates_search_query() {
        for (url, error) in [
            ("/search", SearchError::MissingQuery),
            ("/search?", SearchError::MissingQuery),
            ("/search?foo=bar", SearchError::MissingQuery),
            ("/search?q=", SearchError::EmptyQuery),
            ("/search?q=+%09", SearchError::EmptyQuery),
            ("/search?q=a&q=b", SearchError::DuplicateQuery),
            ("/search?q=&%71=b", SearchError::DuplicateQuery),
            ("/search?q=!banginexistente", SearchError::NotFound),
        ] {
            assert_eq!(resolve_search(url), Err(error), "{url}");
        }
    }

    #[test]
    fn resolves_default_search_and_known_bangs() {
        let google = resolve_search("/search?q=rust").unwrap();
        assert!(google.contains("google.com/search"));
        assert!(google.contains("q=rust"));

        let youtube = resolve_search("/search?q=!yt+rust&foo=bar").unwrap();
        assert!(youtube.contains("youtube.com/results"));
        assert!(youtube.contains("search_query=rust"));

        assert!(resolve_search("/search?q=!yt").is_ok());
    }
}
