use std::{borrow::Cow, collections::BTreeMap};

use worker::{Env, Method, Request, Response, Result};

use crate::bang::suggest_bangs;
use crate::resolver::{Input, Intent, Resolution, URLResult, classify, resolve};
use crate::results;

#[derive(Debug, PartialEq, Eq)]
enum QueryError {
    Missing,
    Duplicate,
    Empty,
}

pub async fn query(req: &Request, env: &Env) -> Result<Response> {
    let url = req.inner().url();
    let query = match query_param(&url) {
        Ok(q) => q,
        Err(e) => return invalid(e),
    };
    match resolve(&query, classify(&query), request_intent(req)?) {
        Resolution::Destination(URLResult::Redirect(url)) => Ok(Response::builder()
            .with_status(307)
            .with_header("Location", &url)?
            .empty()),
        Resolution::Destination(URLResult::NotFound) => {
            Response::error("No search destination found for this query", 404)
        }
        result => results::respond(env, &query, result).await,
    }
}

fn request_intent(req: &Request) -> Result<Intent> {
    if req.method() == Method::Head {
        return Ok(Intent::Head);
    }
    for header in ["Sec-Purpose", "Purpose"] {
        if req
            .headers()
            .get(header)?
            .is_some_and(|v| v.to_ascii_lowercase().contains("prefetch"))
        {
            return Ok(Intent::Prefetch);
        }
    }
    Ok(Intent::Get)
}

pub fn suggest(req: &Request) -> Result<Response> {
    let url = req.inner().url();
    let mut response = match query_param(&url) {
        Err(e) => invalid(e)?,
        Ok(query) => {
            let mut response = suggestions(req, &query)?;
            response
                .headers_mut()
                .set("Content-Type", "application/x-suggestions+json")?;
            response
        }
    };
    response.headers_mut().set("Cache-Control", "no-store")?;
    Ok(response)
}

fn suggestions(req: &Request, query: &str) -> Result<Response> {
    match classify(query) {
        Input::Bang => Response::from_json(&(query, suggest_bangs(query))),
        Input::Search => Response::from_json(&(query, Vec::<String>::new())),
        Input::Action(action) => {
            let (commands, descriptions) = action.suggestions();
            Response::from_json(&(query, commands, descriptions))
        }
        Input::Calculation(value) => {
            let ua = req.headers().get("User-Agent")?.unwrap_or_default();
            calculation_preview(query, &value, &ua)
        }
    }
}

fn calculation_preview(query: &str, value: &str, ua: &str) -> Result<Response> {
    // Keep the original query selectable on browsers without Chromium metadata.
    if ua.contains("Firefox/") || ua.contains("Safari/") && !ua.contains("Chrome/") {
        return Response::from_json(&(query, [query], [value]));
    }
    let descriptions = [""];
    let urls: [&str; 0] = [];
    let types = BTreeMap::from([("google:suggesttype", ["CALCULATOR"])]);
    Response::from_json(&(query, [format!("= {value}")], descriptions, urls, types))
}

fn invalid(error: QueryError) -> Result<Response> {
    match error {
        QueryError::Missing => Response::error("Missing query parameter `q`", 400),
        QueryError::Duplicate => Response::error("Duplicate query parameter `q`", 400),
        QueryError::Empty => Response::error("Query parameter `q` must not be empty", 400),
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
