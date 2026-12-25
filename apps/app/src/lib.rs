mod actions;
pub mod assets;
pub mod bangs;
pub use bangs as bang;
mod calculator;
mod datetime;
mod http;
pub mod resolver;

use worker::{Context, Env, Request, Response, Result, event};

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    http::route(req, env).await
}
