use worker::{Env, Method, Request, Response, ResponseBody, Result};

use super::handlers;

enum Endpoint {
    Health,
    Suggestions,
    Search,
}

pub(crate) async fn route(req: Request, env: Env) -> Result<Response> {
    let endpoint = match req.path().as_str() {
        "/system" => Endpoint::Health,
        "/suggest" => Endpoint::Suggestions,
        "/search" => Endpoint::Search,
        path if path.starts_with("/result") => return Response::error("Not found", 404),
        _ => return env.assets("ASSETS")?.fetch_request(req).await,
    };

    let head = match req.method() {
        Method::Get => false,
        Method::Head => true,
        _ => {
            return Ok(Response::builder()
                .with_status(405)
                .with_header("Allow", "GET,HEAD")?
                .empty());
        }
    };

    let response = match endpoint {
        Endpoint::Health => handlers::health()?,
        Endpoint::Suggestions => handlers::suggest(&req)?,
        Endpoint::Search => handlers::search(&req, &env, head).await?,
    };
    if !head {
        return Ok(response);
    }

    let (builder, body) = response.into_parts();
    match body {
        ResponseBody::Body(bytes) if !matches!(endpoint, Endpoint::Search) => Ok(builder
            .with_header("Content-Length", &bytes.len().to_string())?
            .empty()),
        _ => Ok(builder.empty()),
    }
}
