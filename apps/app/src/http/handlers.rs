use worker::{Env, Request, Response, Result};

use super::{query::query_param, results, suggestions};
use crate::resolver::{Input, Intent, Resolution, classify, resolve};

pub(super) async fn search(req: &Request, env: &Env, head: bool) -> Result<Response> {
    let url = req.inner().url();
    let query = match query_param(&url) {
        Ok(query) => query,
        Err(error) => return error.response(),
    };
    let input = classify(&query);
    let intent = if head {
        Intent::Head
    } else if matches!(input, Input::Action(_)) && is_prefetch(req)? {
        Intent::Prefetch
    } else {
        Intent::Get
    };

    match resolve(input, intent) {
        Resolution::Redirect(url) => Ok(Response::builder()
            .with_status(307)
            .with_header("Location", &url)?
            .empty()),
        Resolution::NotFound => Response::error("No search destination found for this query", 404),
        Resolution::Result(value) => results::value(env, &query, value).await,
        Resolution::Usage(_) if head => results::empty(400),
        Resolution::Usage(message) => results::usage(env, &query, &message).await,
        Resolution::NoContent => results::empty(204),
        Resolution::Inspect => results::empty(200),
        Resolution::Failed => results::failure(),
    }
}

fn is_prefetch(req: &Request) -> Result<bool> {
    for header in ["Sec-Purpose", "Purpose"] {
        if req
            .headers()
            .get(header)?
            .is_some_and(|v| v.to_ascii_lowercase().contains("prefetch"))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn suggest(req: &Request) -> Result<Response> {
    let url = req.inner().url();
    let mut response = match query_param(&url) {
        Err(error) => error.response()?,
        Ok(query) => suggestions::response(req, &query, classify(&query))?,
    };
    response.headers_mut().set("Cache-Control", "no-store")?;
    Ok(response)
}

pub(super) fn health() -> Result<Response> {
    Ok(Response::builder()
        .with_header("Content-Type", "application/json")?
        .fixed(br#"{"message":"OK"}"#.to_vec()))
}
