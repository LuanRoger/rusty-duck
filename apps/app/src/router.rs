use worker::{Env, Method, Request, Response, ResponseBody, Result};

use crate::handlers::{health, query, suggest};

pub async fn route(req: Request, env: Env) -> Result<Response> {
    match req.path().as_str() {
        "/system" => return get(req.method(), health),
        "/search" => return get(req.method(), || query(&req)),
        "/suggest" => return get(req.method(), || suggest(&req)),
        _ => {}
    }

    env.assets("ASSETS")?.fetch_request(req).await
}

fn get(method: Method, handler: impl FnOnce() -> Result<Response>) -> Result<Response> {
    match method {
        Method::Get => handler(),
        Method::Head => {
            let (builder, body) = handler()?.into_parts();
            let length = match body {
                ResponseBody::Empty => 0,
                ResponseBody::Body(bytes) => bytes.len(),
                ResponseBody::Stream(_) => return Ok(builder.empty()),
            };
            Ok(builder
                .with_header("Content-Length", &length.to_string())?
                .empty())
        }
        _ => Ok(Response::builder()
            .with_status(405)
            .with_header("Allow", "GET,HEAD")?
            .empty()),
    }
}
